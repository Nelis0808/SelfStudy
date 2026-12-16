package store

import (
	"errors"
	"fmt"
	"path/filepath"
	"sync"
	"testing"
	"time"
)

// fixedClock and sequential codes make the tests deterministic.
func newTestStore(t *testing.T, opts ...Option) *Store {
	t.Helper()
	n := 0
	base := time.Date(2026, 1, 1, 12, 0, 0, 0, time.UTC)
	all := append([]Option{
		WithClock(func() time.Time { n++; return base.Add(time.Duration(n) * time.Minute) }),
		WithCodeGenerator(func() string { return fmt.Sprintf("code%d", n) }),
	}, opts...)
	s, err := New(all...)
	if err != nil {
		t.Fatal(err)
	}
	return s
}

func TestCreateAndGet(t *testing.T) {
	s := newTestStore(t)
	l, err := s.Create("https://go.dev", "")
	if err != nil {
		t.Fatal(err)
	}
	if l.URL != "https://go.dev" || l.Code == "" || l.Hits != 0 || l.CreatedAt.IsZero() {
		t.Errorf("unexpected link: %+v", l)
	}
	got, err := s.Get(l.Code)
	if err != nil || got != l {
		t.Errorf("Get = %+v, %v; want %+v", got, err, l)
	}
}

func TestCreateValidation(t *testing.T) {
	s := newTestStore(t)
	tests := []struct {
		name, url, code string
		wantErr         error
	}{
		{"empty url", "", "", ErrInvalidURL},
		{"no scheme", "go.dev", "", ErrInvalidURL},
		{"ftp scheme", "ftp://example.com/x", "", ErrInvalidURL},
		{"no host", "https://", "", ErrInvalidURL},
		{"too long", "https://example.com/" + string(make([]byte, 3000)), "", ErrInvalidURL},
		{"short code", "https://go.dev", "ab", ErrInvalidCode},
		{"bad characters", "https://go.dev", "my code!", ErrInvalidCode},
		{"reserved", "https://go.dev", "API", ErrInvalidCode},
		{"ok custom", "https://go.dev/doc", "go-docs", nil},
		{"duplicate custom", "https://go.dev/blog", "go-docs", ErrCodeTaken},
	}
	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			_, err := s.Create(tc.url, tc.code)
			if !errors.Is(err, tc.wantErr) {
				t.Errorf("err = %v, want %v", err, tc.wantErr)
			}
		})
	}
}

func TestResolveCountsHits(t *testing.T) {
	s := newTestStore(t)
	l, _ := s.Create("https://go.dev", "")
	for range 3 {
		u, err := s.Resolve(l.Code)
		if err != nil || u != "https://go.dev" {
			t.Fatalf("Resolve = %q, %v", u, err)
		}
	}
	got, _ := s.Get(l.Code)
	if got.Hits != 3 {
		t.Errorf("Hits = %d, want 3", got.Hits)
	}
	if _, err := s.Resolve("missing"); !errors.Is(err, ErrNotFound) {
		t.Errorf("err = %v, want ErrNotFound", err)
	}
}

func TestListOrderAndDelete(t *testing.T) {
	s := newTestStore(t)
	a, _ := s.Create("https://a.example", "")
	b, _ := s.Create("https://b.example", "")
	c, _ := s.Create("https://c.example", "")
	list := s.List()
	if len(list) != 3 || list[0].Code != a.Code || list[1].Code != b.Code || list[2].Code != c.Code {
		t.Errorf("List = %+v, want a, b, c in creation order", list)
	}
	if err := s.Delete(b.Code); err != nil {
		t.Fatal(err)
	}
	if err := s.Delete(b.Code); !errors.Is(err, ErrNotFound) {
		t.Errorf("second delete err = %v, want ErrNotFound", err)
	}
	if got := len(s.List()); got != 2 {
		t.Errorf("len after delete = %d, want 2", got)
	}
}

func TestReturnedLinksAreCopies(t *testing.T) {
	s := newTestStore(t)
	l, _ := s.Create("https://go.dev", "")
	l.URL = "https://evil.example" // changing our copy...
	got, _ := s.Get(l.Code)
	if got.URL != "https://go.dev" { // ...must not change the stored link
		t.Errorf("store was modified through a returned value: %+v", got)
	}
}

func TestPersistence(t *testing.T) {
	path := filepath.Join(t.TempDir(), "data", "links.json") // the "data" folder does not exist yet
	s1 := newTestStore(t, WithFile(path))
	l, err := s1.Create("https://go.dev", "golang")
	if err != nil {
		t.Fatal(err)
	}
	s1.Resolve(l.Code)
	s1.Resolve(l.Code)
	if err := s1.Save(); err != nil { // hits are saved by Save, not on each redirect
		t.Fatal(err)
	}

	s2, err := New(WithFile(path)) // a "restart"
	if err != nil {
		t.Fatal(err)
	}
	got, err := s2.Get("golang")
	if err != nil || got.Hits != 2 || got.URL != "https://go.dev" {
		t.Errorf("after reload: %+v, %v", got, err)
	}
}

func TestCorruptFileIsAnError(t *testing.T) {
	path := filepath.Join(t.TempDir(), "links.json")
	if err := writeFile(path, "{not json"); err != nil {
		t.Fatal(err)
	}
	if _, err := New(WithFile(path)); err == nil {
		t.Error("expected an error for a corrupt data file")
	}
}

func TestRandomCodeLooksRight(t *testing.T) {
	seen := map[string]bool{}
	for range 200 {
		c := randomCode()
		if len(c) != codeLength || seen[c] {
			t.Fatalf("bad or repeated code %q", c)
		}
		seen[c] = true
	}
}

// Run with -race: many goroutines hammer one link.
func TestConcurrentResolve(t *testing.T) {
	s := newTestStore(t)
	l, _ := s.Create("https://go.dev", "")
	var wg sync.WaitGroup
	for range 50 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for range 20 {
				s.Resolve(l.Code)
				s.Get(l.Code)
				s.List()
			}
		}()
	}
	wg.Wait()
	if got, _ := s.Get(l.Code); got.Hits != 1000 {
		t.Errorf("Hits = %d, want 1000", got.Hits)
	}
}
