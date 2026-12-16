// Package store keeps the short links in memory and (optionally) in a JSON file.
//
// It is safe for use by many goroutines at once: HTTP handlers run concurrently,
// so every method takes the mutex (lessons 14 and 16).
package store

import (
	"crypto/rand"
	"encoding/json"
	"errors"
	"fmt"
	"math/big"
	"net/url"
	"os"
	"path/filepath"
	"regexp"
	"slices"
	"strings"
	"sync"
	"time"
)

// Link is one short link. It is returned BY VALUE so callers can never change
// the store's internal state by accident.
type Link struct {
	Code      string    `json:"code"`
	URL       string    `json:"url"`
	Hits      int       `json:"hits"`
	CreatedAt time.Time `json:"created_at"`
}

// Sentinel errors: callers test them with errors.Is (lesson 11).
var (
	ErrNotFound    = errors.New("link not found")
	ErrCodeTaken   = errors.New("code already in use")
	ErrInvalidURL  = errors.New("invalid url")
	ErrInvalidCode = errors.New("invalid code")
)

const (
	maxURLLength = 2048
	alphabet     = "0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ"
	codeLength   = 7
)

var codePattern = regexp.MustCompile(`^[A-Za-z0-9_-]{3,32}$`)

// reserved codes would clash with the API routes.
var reserved = []string{"api", "healthz"}

// Store is the link database.
type Store struct {
	mu      sync.RWMutex
	links   map[string]*Link
	path    string // "" = memory only
	now     func() time.Time
	newCode func() string
}

// Option configures a Store (the "functional options" pattern: New stays
// short, and callers only mention what they want to change).
type Option func(*Store)

// WithFile makes the store load from, and save to, a JSON file.
func WithFile(path string) Option { return func(s *Store) { s.path = path } }

// WithClock replaces time.Now (used by tests to get predictable timestamps).
func WithClock(now func() time.Time) Option { return func(s *Store) { s.now = now } }

// WithCodeGenerator replaces the random code generator (used by tests).
func WithCodeGenerator(f func() string) Option { return func(s *Store) { s.newCode = f } }

// New creates a store. With WithFile it loads existing links if the file exists.
func New(opts ...Option) (*Store, error) {
	s := &Store{
		links:   make(map[string]*Link),
		now:     time.Now,
		newCode: randomCode,
	}
	for _, o := range opts {
		o(s)
	}
	if s.path != "" {
		if err := s.load(); err != nil {
			return nil, err
		}
	}
	return s, nil
}

// Create validates the URL and stores a new link. If customCode is empty a random
// code is generated.
func (s *Store) Create(rawURL, customCode string) (Link, error) {
	if err := validateURL(rawURL); err != nil {
		return Link{}, err
	}
	if customCode != "" {
		if err := validateCode(customCode); err != nil {
			return Link{}, err
		}
	}

	s.mu.Lock()
	defer s.mu.Unlock()

	code := customCode
	if code == "" {
		var err error
		if code, err = s.uniqueCode(); err != nil {
			return Link{}, err
		}
	} else if _, taken := s.links[code]; taken {
		return Link{}, fmt.Errorf("%w: %q", ErrCodeTaken, code)
	}

	l := &Link{Code: code, URL: rawURL, CreatedAt: s.now().UTC()}
	s.links[code] = l
	if err := s.saveLocked(); err != nil {
		delete(s.links, code) // roll back: memory must not run ahead of the disk
		return Link{}, err
	}
	return *l, nil
}

// Get returns a link without counting a visit.
func (s *Store) Get(code string) (Link, error) {
	s.mu.RLock()
	defer s.mu.RUnlock()
	l, ok := s.links[code]
	if !ok {
		return Link{}, ErrNotFound
	}
	return *l, nil
}

// Resolve returns the target URL and counts one visit.
func (s *Store) Resolve(code string) (string, error) {
	s.mu.Lock() // a write lock, because Hits changes
	defer s.mu.Unlock()
	l, ok := s.links[code]
	if !ok {
		return "", ErrNotFound
	}
	l.Hits++
	return l.URL, nil
}

// List returns all links, oldest first.
func (s *Store) List() []Link {
	s.mu.RLock()
	defer s.mu.RUnlock()
	return s.sortedLocked()
}

// Delete removes a link.
func (s *Store) Delete(code string) error {
	s.mu.Lock()
	defer s.mu.Unlock()
	l, ok := s.links[code]
	if !ok {
		return ErrNotFound
	}
	delete(s.links, code)
	if err := s.saveLocked(); err != nil {
		s.links[code] = l
		return err
	}
	return nil
}

// Save writes the store to its file now (a no-op for a memory-only store).
// Visit counts are NOT written on every redirect (that would hit the disk on
// every request), so the program calls Save periodically and on shutdown.
func (s *Store) Save() error {
	s.mu.RLock()
	defer s.mu.RUnlock()
	return s.saveLocked()
}

// ---------- internals ----------

func (s *Store) sortedLocked() []Link {
	out := make([]Link, 0, len(s.links))
	for _, l := range s.links {
		out = append(out, *l)
	}
	slices.SortFunc(out, func(a, b Link) int {
		if c := a.CreatedAt.Compare(b.CreatedAt); c != 0 {
			return c
		}
		return strings.Compare(a.Code, b.Code) // stable order when timestamps are equal
	})
	return out
}

func (s *Store) uniqueCode() (string, error) {
	for range 10 {
		c := s.newCode()
		if _, taken := s.links[c]; !taken {
			return c, nil
		}
	}
	return "", errors.New("could not generate a unique code")
}

func (s *Store) load() error {
	data, err := os.ReadFile(s.path)
	if errors.Is(err, os.ErrNotExist) {
		return nil // first run: nothing to load
	}
	if err != nil {
		return fmt.Errorf("load %s: %w", s.path, err)
	}
	var links []Link
	if err := json.Unmarshal(data, &links); err != nil {
		return fmt.Errorf("load %s: %w", s.path, err)
	}
	for i := range links {
		s.links[links[i].Code] = &links[i]
	}
	return nil
}

// saveLocked must be called with the lock held. It writes to a temporary file
// and renames it, so a crash never leaves a half-written data file.
func (s *Store) saveLocked() error {
	if s.path == "" {
		return nil
	}
	data, err := json.MarshalIndent(s.sortedLocked(), "", "  ")
	if err != nil {
		return err
	}
	if err := os.MkdirAll(filepath.Dir(s.path), 0o755); err != nil {
		return err
	}
	tmp, err := os.CreateTemp(filepath.Dir(s.path), ".links-*.tmp")
	if err != nil {
		return err
	}
	defer os.Remove(tmp.Name()) // harmless after a successful rename
	if _, err := tmp.Write(data); err != nil {
		tmp.Close()
		return err
	}
	if err := tmp.Close(); err != nil {
		return err
	}
	return os.Rename(tmp.Name(), s.path)
}

func validateURL(raw string) error {
	if len(raw) == 0 || len(raw) > maxURLLength {
		return fmt.Errorf("%w: must be 1-%d characters", ErrInvalidURL, maxURLLength)
	}
	u, err := url.Parse(raw)
	if err != nil {
		return fmt.Errorf("%w: %v", ErrInvalidURL, err)
	}
	if u.Scheme != "http" && u.Scheme != "https" {
		return fmt.Errorf("%w: scheme must be http or https", ErrInvalidURL)
	}
	if u.Host == "" {
		return fmt.Errorf("%w: missing host", ErrInvalidURL)
	}
	return nil
}

func validateCode(code string) error {
	if !codePattern.MatchString(code) {
		return fmt.Errorf("%w: use 3-32 letters, digits, - or _", ErrInvalidCode)
	}
	if slices.Contains(reserved, strings.ToLower(code)) {
		return fmt.Errorf("%w: %q is reserved", ErrInvalidCode, code)
	}
	return nil
}

// randomCode makes an unguessable code with crypto/rand (not math/rand, which
// is predictable and meant for simulations).
func randomCode() string {
	b := make([]byte, codeLength)
	limit := big.NewInt(int64(len(alphabet)))
	for i := range b {
		n, err := rand.Int(rand.Reader, limit)
		if err != nil {
			panic(err) // the system's random source failing is unrecoverable
		}
		b[i] = alphabet[n.Int64()]
	}
	return string(b)
}
