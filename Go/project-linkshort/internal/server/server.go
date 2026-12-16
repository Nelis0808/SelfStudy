// Package server is the HTTP layer: routing, JSON in and out, status codes and
// middleware. It knows nothing about files or maps — only about the LinkStore
// interface, which makes it easy to test (see server_test.go).
package server

import (
	"encoding/json"
	"errors"
	"fmt"
	"log/slog"
	"net/http"
	"strings"
	"time"

	"gokit/project-linkshort/internal/store"
)

// LinkStore is what the server needs from a database. The server DEFINES the
// interface (consumer-side interface: "accept interfaces, return structs"),
// and *store.Store happens to satisfy it. Tests can pass a fake.
type LinkStore interface {
	Create(rawURL, customCode string) (store.Link, error)
	Get(code string) (store.Link, error)
	Resolve(code string) (string, error)
	List() []store.Link
	Delete(code string) error
}

type server struct {
	store   LinkStore
	baseURL string
	log     *slog.Logger
}

// New builds the complete HTTP handler. baseURL is only used to show full short
// links in API responses, e.g. "http://localhost:8080".
func New(s LinkStore, baseURL string, log *slog.Logger) http.Handler {
	srv := &server{store: s, baseURL: strings.TrimRight(baseURL, "/"), log: log}

	mux := http.NewServeMux()
	mux.HandleFunc("GET /{$}", srv.handleIndex) // exactly "/"
	mux.HandleFunc("GET /healthz", srv.handleHealth)
	mux.HandleFunc("POST /api/links", srv.handleCreate)
	mux.HandleFunc("GET /api/links", srv.handleList)
	mux.HandleFunc("GET /api/links/{code}", srv.handleGet)
	mux.HandleFunc("DELETE /api/links/{code}", srv.handleDelete)
	mux.HandleFunc("GET /{code}", srv.handleRedirect) // the short link itself

	// Middleware wraps from the inside out: recover is the innermost guard.
	var h http.Handler = mux
	h = srv.recoverPanics(h)
	h = srv.logRequests(h)
	return h
}

// linkResponse is the JSON shape clients see (the store's Link plus the full short URL).
type linkResponse struct {
	Code      string    `json:"code"`
	ShortURL  string    `json:"short_url"`
	URL       string    `json:"url"`
	Hits      int       `json:"hits"`
	CreatedAt time.Time `json:"created_at"`
}

func (s *server) toResponse(l store.Link) linkResponse {
	return linkResponse{
		Code:      l.Code,
		ShortURL:  s.baseURL + "/" + l.Code,
		URL:       l.URL,
		Hits:      l.Hits,
		CreatedAt: l.CreatedAt,
	}
}

func (s *server) handleIndex(w http.ResponseWriter, r *http.Request) {
	w.Header().Set("Content-Type", "text/plain; charset=utf-8")
	fmt.Fprint(w, "linkshort: POST /api/links {\"url\": \"https://...\"} to create a short link\n")
}

func (s *server) handleHealth(w http.ResponseWriter, r *http.Request) {
	writeJSON(w, http.StatusOK, map[string]string{"status": "ok"})
}

func (s *server) handleCreate(w http.ResponseWriter, r *http.Request) {
	var in struct {
		URL  string `json:"url"`
		Code string `json:"code"`
	}
	r.Body = http.MaxBytesReader(w, r.Body, 1<<16) // 64 KB is plenty
	dec := json.NewDecoder(r.Body)
	dec.DisallowUnknownFields()
	if err := dec.Decode(&in); err != nil {
		writeError(w, http.StatusBadRequest, "request body must be JSON like {\"url\":\"https://example.com\"}")
		return
	}
	link, err := s.store.Create(in.URL, in.Code)
	if err != nil {
		s.writeStoreError(w, err)
		return
	}
	w.Header().Set("Location", "/api/links/"+link.Code)
	writeJSON(w, http.StatusCreated, s.toResponse(link))
}

func (s *server) handleList(w http.ResponseWriter, r *http.Request) {
	links := s.store.List()
	out := make([]linkResponse, 0, len(links)) // make, so an empty list is [] and not null
	for _, l := range links {
		out = append(out, s.toResponse(l))
	}
	writeJSON(w, http.StatusOK, out)
}

func (s *server) handleGet(w http.ResponseWriter, r *http.Request) {
	l, err := s.store.Get(r.PathValue("code"))
	if err != nil {
		s.writeStoreError(w, err)
		return
	}
	writeJSON(w, http.StatusOK, s.toResponse(l))
}

func (s *server) handleDelete(w http.ResponseWriter, r *http.Request) {
	if err := s.store.Delete(r.PathValue("code")); err != nil {
		s.writeStoreError(w, err)
		return
	}
	w.WriteHeader(http.StatusNoContent)
}

func (s *server) handleRedirect(w http.ResponseWriter, r *http.Request) {
	target, err := s.store.Resolve(r.PathValue("code"))
	if err != nil {
		s.writeStoreError(w, err)
		return
	}
	http.Redirect(w, r, target, http.StatusFound) // 302: temporary, so browsers don't cache it forever
}

// writeStoreError turns domain errors into HTTP status codes in ONE place.
func (s *server) writeStoreError(w http.ResponseWriter, err error) {
	switch {
	case errors.Is(err, store.ErrNotFound):
		writeError(w, http.StatusNotFound, err.Error())
	case errors.Is(err, store.ErrCodeTaken):
		writeError(w, http.StatusConflict, err.Error())
	case errors.Is(err, store.ErrInvalidURL), errors.Is(err, store.ErrInvalidCode):
		writeError(w, http.StatusBadRequest, err.Error())
	default:
		s.log.Error("unexpected store error", "err", err)
		writeError(w, http.StatusInternalServerError, "internal error") // never leak internals to clients
	}
}

func writeJSON(w http.ResponseWriter, status int, v any) {
	w.Header().Set("Content-Type", "application/json")
	w.WriteHeader(status)
	if err := json.NewEncoder(w).Encode(v); err != nil {
		// The status line is already sent; all we can do is note it.
		slog.Default().Error("encode response", "err", err)
	}
}

func writeError(w http.ResponseWriter, status int, msg string) {
	writeJSON(w, status, map[string]string{"error": msg})
}

// ---------- middleware ----------

// statusRecorder remembers the status code so the logger can report it.
type statusRecorder struct {
	http.ResponseWriter
	status int
}

func (r *statusRecorder) WriteHeader(code int) {
	r.status = code
	r.ResponseWriter.WriteHeader(code)
}

func (s *server) logRequests(next http.Handler) http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		start := time.Now()
		rec := &statusRecorder{ResponseWriter: w, status: http.StatusOK}
		next.ServeHTTP(rec, r)
		s.log.Info("request", "method", r.Method, "path", r.URL.Path, "status", rec.status, "duration", time.Since(start).Round(time.Microsecond))
	})
}

// recoverPanics keeps one buggy request from killing the whole server.
func (s *server) recoverPanics(next http.Handler) http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		defer func() {
			if rec := recover(); rec != nil {
				s.log.Error("panic in handler", "panic", rec, "path", r.URL.Path)
				writeError(w, http.StatusInternalServerError, "internal error")
			}
		}()
		next.ServeHTTP(w, r)
	})
}
