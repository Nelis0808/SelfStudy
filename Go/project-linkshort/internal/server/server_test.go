package server

import (
	"encoding/json"
	"errors"
	"io"
	"log/slog"
	"net/http"
	"net/http/httptest"
	"strings"
	"sync"
	"testing"

	"gokit/project-linkshort/internal/store"
)

var quietLog = slog.New(slog.NewTextHandler(io.Discard, nil))

// newHandler builds a server on top of a REAL in-memory store.
func newHandler(t *testing.T) http.Handler {
	t.Helper()
	s, err := store.New()
	if err != nil {
		t.Fatal(err)
	}
	return New(s, "http://short.test", quietLog)
}

// do sends one request through the handler without any network (httptest).
func do(t *testing.T, h http.Handler, method, path, body string) *httptest.ResponseRecorder {
	t.Helper()
	var rdr io.Reader
	if body != "" {
		rdr = strings.NewReader(body)
	}
	req := httptest.NewRequest(method, path, rdr)
	rec := httptest.NewRecorder()
	h.ServeHTTP(rec, req)
	return rec
}

func decode[T any](t *testing.T, rec *httptest.ResponseRecorder) T {
	t.Helper()
	var v T
	if err := json.Unmarshal(rec.Body.Bytes(), &v); err != nil {
		t.Fatalf("response is not valid JSON: %v\n%s", err, rec.Body.String())
	}
	return v
}

func TestCreateThenRedirect(t *testing.T) {
	h := newHandler(t)

	rec := do(t, h, "POST", "/api/links", `{"url":"https://go.dev/doc"}`)
	if rec.Code != http.StatusCreated {
		t.Fatalf("create status = %d, body %s", rec.Code, rec.Body)
	}
	created := decode[linkResponse](t, rec)
	if created.URL != "https://go.dev/doc" || created.Code == "" {
		t.Fatalf("created = %+v", created)
	}
	if want := "http://short.test/" + created.Code; created.ShortURL != want {
		t.Errorf("short_url = %q, want %q", created.ShortURL, want)
	}
	if loc := rec.Header().Get("Location"); loc != "/api/links/"+created.Code {
		t.Errorf("Location = %q", loc)
	}

	// Follow the short link: expect 302 and the right Location (the recorder does not follow redirects).
	rec = do(t, h, "GET", "/"+created.Code, "")
	if rec.Code != http.StatusFound || rec.Header().Get("Location") != "https://go.dev/doc" {
		t.Errorf("redirect = %d %q", rec.Code, rec.Header().Get("Location"))
	}

	// The visit was counted.
	rec = do(t, h, "GET", "/api/links/"+created.Code, "")
	if got := decode[linkResponse](t, rec); got.Hits != 1 {
		t.Errorf("hits = %d, want 1", got.Hits)
	}
}

func TestCreateErrors(t *testing.T) {
	h := newHandler(t)
	do(t, h, "POST", "/api/links", `{"url":"https://a.example","code":"taken"}`)

	tests := []struct {
		name, body string
		want       int
	}{
		{"not json", `hello`, http.StatusBadRequest},
		{"unknown field", `{"url":"https://a.example","colour":"red"}`, http.StatusBadRequest},
		{"missing url", `{}`, http.StatusBadRequest},
		{"bad scheme", `{"url":"javascript:alert(1)"}`, http.StatusBadRequest},
		{"bad code", `{"url":"https://a.example","code":"x"}`, http.StatusBadRequest},
		{"reserved code", `{"url":"https://a.example","code":"api"}`, http.StatusBadRequest},
		{"code taken", `{"url":"https://b.example","code":"taken"}`, http.StatusConflict},
	}
	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			rec := do(t, h, "POST", "/api/links", tc.body)
			if rec.Code != tc.want {
				t.Errorf("status = %d, want %d (body %s)", rec.Code, tc.want, rec.Body)
			}
			if msg := decode[map[string]string](t, rec)["error"]; msg == "" {
				t.Error("error responses must carry an \"error\" message")
			}
		})
	}
}

func TestListAndDelete(t *testing.T) {
	h := newHandler(t)

	// An empty list is [] (not null) — clients rely on that.
	rec := do(t, h, "GET", "/api/links", "")
	if strings.TrimSpace(rec.Body.String()) != "[]" {
		t.Errorf("empty list body = %q", rec.Body.String())
	}

	do(t, h, "POST", "/api/links", `{"url":"https://a.example","code":"aaa"}`)
	do(t, h, "POST", "/api/links", `{"url":"https://b.example","code":"bbb"}`)
	list := decode[[]linkResponse](t, do(t, h, "GET", "/api/links", ""))
	if len(list) != 2 {
		t.Fatalf("list = %+v", list)
	}

	if rec := do(t, h, "DELETE", "/api/links/aaa", ""); rec.Code != http.StatusNoContent {
		t.Errorf("delete status = %d", rec.Code)
	}
	if rec := do(t, h, "DELETE", "/api/links/aaa", ""); rec.Code != http.StatusNotFound {
		t.Errorf("second delete status = %d", rec.Code)
	}
	if rec := do(t, h, "GET", "/aaa", ""); rec.Code != http.StatusNotFound {
		t.Errorf("deleted link should be 404, got %d", rec.Code)
	}
}

func TestRoutingBasics(t *testing.T) {
	h := newHandler(t)
	tests := []struct {
		method, path string
		want         int
	}{
		{"GET", "/", http.StatusOK},
		{"GET", "/healthz", http.StatusOK},
		{"GET", "/does-not-exist", http.StatusNotFound},
		{"GET", "/api/links/nope", http.StatusNotFound},
		{"PUT", "/api/links", http.StatusMethodNotAllowed}, // wrong method on a known path
		{"POST", "/healthz", http.StatusMethodNotAllowed},
	}
	for _, tc := range tests {
		if rec := do(t, h, tc.method, tc.path, ""); rec.Code != tc.want {
			t.Errorf("%s %s = %d, want %d", tc.method, tc.path, rec.Code, tc.want)
		}
	}
}

// ---------- a fake store proves the interface is useful ----------

type brokenStore struct{ LinkStore }

func (brokenStore) Create(string, string) (store.Link, error) {
	return store.Link{}, errors.New("disk on fire")
}
func (brokenStore) Resolve(string) (string, error) { panic("boom") }

func TestInternalErrorsAreHiddenFromClients(t *testing.T) {
	h := New(brokenStore{}, "http://short.test", quietLog)

	rec := do(t, h, "POST", "/api/links", `{"url":"https://a.example"}`)
	if rec.Code != http.StatusInternalServerError || strings.Contains(rec.Body.String(), "disk on fire") {
		t.Errorf("status %d body %s: internals must not leak", rec.Code, rec.Body)
	}

	// A panic inside a handler becomes a 500, and the server keeps working.
	rec = do(t, h, "GET", "/abc", "")
	if rec.Code != http.StatusInternalServerError {
		t.Errorf("panic status = %d, want 500", rec.Code)
	}
}

// Run with -race: many clients at once against one server.
func TestConcurrentRequests(t *testing.T) {
	h := newHandler(t)
	do(t, h, "POST", "/api/links", `{"url":"https://a.example","code":"busy"}`)
	var wg sync.WaitGroup
	for range 40 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for range 10 {
				do(t, h, "GET", "/busy", "")
				do(t, h, "GET", "/api/links", "")
			}
		}()
	}
	wg.Wait()
	got := decode[linkResponse](t, do(t, h, "GET", "/api/links/busy", ""))
	if got.Hits != 400 {
		t.Errorf("hits = %d, want 400", got.Hits)
	}
}
