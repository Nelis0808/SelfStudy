// Command linkshort runs the URL-shortener web service.
//
//	go run ./project-linkshort/cmd/linkshort                       # memory only
//	go run ./project-linkshort/cmd/linkshort -data data/links.json # keep links between runs
//	go run ./project-linkshort/cmd/linkshort -addr :9000 -base-url http://localhost:9000
//
// Stop it with Ctrl+C: it finishes running requests and saves the visit counts.
package main

import (
	"context"
	"errors"
	"flag"
	"fmt"
	"log/slog"
	"net/http"
	"os"
	"os/signal"
	"syscall"
	"time"

	"gokit/project-linkshort/internal/server"
	"gokit/project-linkshort/internal/store"
)

func main() {
	if err := run(); err != nil {
		fmt.Fprintln(os.Stderr, "linkshort:", err)
		os.Exit(1)
	}
}

// run holds the real logic and RETURNS errors; main only turns them into an
// exit code. This keeps defer statements working (os.Exit skips them).
func run() error {
	addr := flag.String("addr", "127.0.0.1:8080", "address to listen on (host:port)")
	baseURL := flag.String("base-url", "", "public base URL shown in short links (default http://<addr>)")
	dataFile := flag.String("data", "", "JSON file to keep links in (empty = memory only)")
	flag.Parse()

	log := slog.New(slog.NewTextHandler(os.Stderr, nil))
	if *baseURL == "" {
		*baseURL = "http://" + *addr
	}

	var opts []store.Option
	if *dataFile != "" {
		opts = append(opts, store.WithFile(*dataFile))
	}
	st, err := store.New(opts...)
	if err != nil {
		return err
	}

	srv := &http.Server{
		Addr:              *addr,
		Handler:           server.New(st, *baseURL, log),
		ReadHeaderTimeout: 5 * time.Second,
		ReadTimeout:       10 * time.Second,
		WriteTimeout:      10 * time.Second,
		IdleTimeout:       60 * time.Second,
	}

	// ctx is cancelled when the user presses Ctrl+C or the system sends SIGTERM
	// (what Docker and systemd send to ask a program to stop).
	ctx, stop := signal.NotifyContext(context.Background(), os.Interrupt, syscall.SIGTERM)
	defer stop()

	// Save visit counts every 30 seconds (goroutine + ticker + context, lessons 14-17).
	if *dataFile != "" {
		go autosave(ctx, st, 30*time.Second, log)
	}

	serveErr := make(chan error, 1)
	go func() {
		log.Info("listening", "addr", *addr, "base_url", *baseURL, "data", *dataFile)
		serveErr <- srv.ListenAndServe()
	}()

	select {
	case err := <-serveErr: // the server failed to start (e.g. port already in use)
		return err
	case <-ctx.Done():
		log.Info("shutting down")
	}

	shutdownCtx, cancel := context.WithTimeout(context.Background(), 10*time.Second)
	defer cancel()
	if err := srv.Shutdown(shutdownCtx); err != nil && !errors.Is(err, http.ErrServerClosed) {
		return fmt.Errorf("shutdown: %w", err)
	}
	if err := st.Save(); err != nil {
		return fmt.Errorf("final save: %w", err)
	}
	log.Info("bye")
	return nil
}

func autosave(ctx context.Context, st *store.Store, every time.Duration, log *slog.Logger) {
	t := time.NewTicker(every)
	defer t.Stop()
	for {
		select {
		case <-ctx.Done():
			return
		case <-t.C:
			if err := st.Save(); err != nil {
				log.Error("autosave failed", "err", err)
			}
		}
	}
}
