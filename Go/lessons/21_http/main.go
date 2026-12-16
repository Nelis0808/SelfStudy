// ============================================================
// Lesson 21 — HTTP: a server and a client with only the standard library
//
// RUN: go run ./lessons/21_http
//
// net/http is production-grade: Go's own services (and many big companies')
// serve traffic with it directly. This lesson starts a server on a free local
// port, calls it with the client, and shuts it down — so it runs and ends by itself.
// ============================================================

package main

import (
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"log"
	"net"
	"net/http"
	"strings"
	"sync"
	"time"
)

type Note struct {
	ID   int    `json:"id"`
	Text string `json:"text"`
}

// A tiny in-memory store. The handlers run in DIFFERENT goroutines (one per request),
// so shared state needs a mutex — lessons 14 and 16 in action.
type Store struct {
	mu    sync.Mutex
	notes []Note
}

func (s *Store) Add(text string) Note {
	s.mu.Lock()
	defer s.mu.Unlock()
	n := Note{ID: len(s.notes) + 1, Text: text}
	s.notes = append(s.notes, n)
	return n
}

func (s *Store) All() []Note {
	s.mu.Lock()
	defer s.mu.Unlock()
	return append([]Note(nil), s.notes...) // return a copy
}

// Small helper: write a JSON response with the right header and status.
func writeJSON(w http.ResponseWriter, status int, v any) {
	w.Header().Set("Content-Type", "application/json")
	w.WriteHeader(status) // headers must be set BEFORE WriteHeader/Write
	json.NewEncoder(w).Encode(v)
}

// Middleware = a function that wraps a handler: logging, auth, timeouts, ...
func logging(next http.Handler) http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		start := time.Now()
		next.ServeHTTP(w, r)
		_ = start // a real logger would print time.Since(start); omitted so this lesson's output is stable
		log.Printf("handled %s %s", r.Method, r.URL.Path)
	})
}

func newServer(store *Store) http.Handler {
	mux := http.NewServeMux()

	// Go 1.22+: method and path wildcards right in the pattern.
	mux.HandleFunc("GET /hello/{name}", func(w http.ResponseWriter, r *http.Request) {
		fmt.Fprintf(w, "Hello, %s!\n", r.PathValue("name"))
	})

	mux.HandleFunc("GET /notes", func(w http.ResponseWriter, r *http.Request) {
		writeJSON(w, http.StatusOK, store.All())
	})

	mux.HandleFunc("POST /notes", func(w http.ResponseWriter, r *http.Request) {
		var in struct {
			Text string `json:"text"`
		}
		r.Body = http.MaxBytesReader(w, r.Body, 1<<20) // never trust request size
		if err := json.NewDecoder(r.Body).Decode(&in); err != nil || strings.TrimSpace(in.Text) == "" {
			writeJSON(w, http.StatusBadRequest, map[string]string{"error": "send JSON like {\"text\":\"...\"}"})
			return
		}
		writeJSON(w, http.StatusCreated, store.Add(in.Text))
	})

	return logging(mux)
}

func main() {
	log.SetFlags(0) // no timestamps, to keep the output readable

	// ---------- start the server on a free port ----------
	ln, err := net.Listen("tcp", "127.0.0.1:0") // port 0 = "pick any free port"
	if err != nil {
		log.Fatal(err)
	}
	base := "http://" + ln.Addr().String()
	srv := &http.Server{
		Handler:           newServer(&Store{}),
		ReadHeaderTimeout: 5 * time.Second, // ALWAYS set timeouts on a real server
	}
	go func() {
		if err := srv.Serve(ln); !errors.Is(err, http.ErrServerClosed) {
			log.Fatal(err)
		}
	}()

	// ---------- the client ----------
	// The default client has NO timeout. Make your own.
	client := &http.Client{Timeout: 3 * time.Second}

	resp, err := client.Get(base + "/hello/Gopher")
	if err != nil {
		log.Fatal(err)
	}
	body, _ := io.ReadAll(resp.Body)
	resp.Body.Close() // ALWAYS close the body or connections leak
	fmt.Printf("GET /hello/Gopher -> %d %q\n", resp.StatusCode, strings.TrimSpace(string(body)))

	post := func(payload string) {
		resp, err := client.Post(base+"/notes", "application/json", strings.NewReader(payload))
		if err != nil {
			log.Fatal(err)
		}
		defer resp.Body.Close()
		b, _ := io.ReadAll(resp.Body)
		fmt.Printf("POST /notes %s -> %d %s", payload, resp.StatusCode, b)
	}
	post(`{"text":"learn handlers"}`)
	post(`{"text":"learn middleware"}`)
	post(`{"oops": true}`)

	// A request with a context (cancellation / deadline per call):
	ctx, cancel := context.WithTimeout(context.Background(), time.Second)
	defer cancel()
	req, _ := http.NewRequestWithContext(ctx, http.MethodGet, base+"/notes", nil)
	req.Header.Set("Accept", "application/json")
	resp, err = client.Do(req)
	if err != nil {
		log.Fatal(err)
	}
	var notes []Note
	json.NewDecoder(resp.Body).Decode(&notes)
	resp.Body.Close()
	fmt.Println("GET /notes ->", resp.StatusCode, notes)

	// Wrong method on a known path: the mux answers 405 for you.
	resp, _ = client.Post(base+"/hello/x", "text/plain", nil)
	resp.Body.Close()
	fmt.Println("POST /hello/x ->", resp.StatusCode)
	resp, _ = client.Get(base + "/nope")
	resp.Body.Close()
	fmt.Println("GET /nope ->", resp.StatusCode)

	// ---------- graceful shutdown: finish running requests, then stop ----------
	shutdownCtx, stop := context.WithTimeout(context.Background(), 2*time.Second)
	defer stop()
	if err := srv.Shutdown(shutdownCtx); err != nil {
		log.Fatal(err)
	}
	fmt.Println("server stopped cleanly")
}

// TESTING HANDLERS WITHOUT A NETWORK
//   net/http/httptest gives you a fake ResponseWriter and request:
//       rec := httptest.NewRecorder()
//       req := httptest.NewRequest("GET", "/notes", nil)
//       handler.ServeHTTP(rec, req)          // rec.Code, rec.Body ...
//   The project in this kit (project-linkshort) is tested exactly like this.
//
// TRY THIS
//   1. Add `DELETE /notes/{id}` (parse with strconv.Atoi(r.PathValue("id"))).
//   2. Make a handler sleep 2s and watch the client's 3s timeout vs a 1s ctx timeout.
//   3. Start a server that stays up: replace the port with ":8080", remove the
//      client part, and open http://localhost:8080/hello/you in your browser.
//
// NEXT: lesson 22 — command-line flags, time and structured logging.
