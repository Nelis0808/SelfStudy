// ============================================================
// Lesson 22 — Command-line flags, environment, time and structured logging
//
// RUN: go run ./lessons/22_cli_time_slog
//      go run ./lessons/22_cli_time_slog -name Ann -times 2 -v extra1 extra2
//      NAME_FROM_ENV=Bob go run ./lessons/22_cli_time_slog          (Linux/macOS)
//      $env:NAME_FROM_ENV="Bob"; go run ./lessons/22_cli_time_slog   (PowerShell)
// ============================================================

package main

import (
	"flag"
	"fmt"
	"log/slog"
	"os"
	"strings"
	"time"
)

func main() {
	// ---------- flags (the standard library's argument parser) ----------
	name := flag.String("name", "world", "who to greet") // returns a *string
	times := flag.Int("times", 1, "how many times")
	verbose := flag.Bool("v", false, "verbose logging")
	timeout := flag.Duration("timeout", 2*time.Second, "e.g. 500ms, 1m30s") // parses durations!
	flag.Usage = func() {
		fmt.Fprintf(flag.CommandLine.Output(), "Usage: %s [flags] [words...]\n", os.Args[0])
		flag.PrintDefaults()
	}
	flag.Parse() // call once, after defining all flags

	// Environment variables: a common way to configure servers and containers.
	if env := os.Getenv("NAME_FROM_ENV"); env != "" && *name == "world" {
		*name = env
	}

	// ---------- structured logging with log/slog (Go 1.21+) ----------
	level := slog.LevelInfo
	if *verbose {
		level = slog.LevelDebug
	}
	logger := slog.New(slog.NewTextHandler(os.Stdout, &slog.HandlerOptions{
		Level: level,
		ReplaceAttr: func(groups []string, a slog.Attr) slog.Attr {
			if a.Key == slog.TimeKey {
				return slog.Attr{} // drop the timestamp so the output of this lesson is stable
			}
			return a
		},
	}))
	logger.Debug("flags parsed", "name", *name, "times", *times) // key/value pairs, not a formatted string
	logger.Info("starting", "timeout", *timeout, "extra_args", flag.NArg())
	logger.Warn("example warning", "reason", "demo")
	logger.Error("example error", "err", fmt.Errorf("something broke: %w", os.ErrNotExist))
	// Use slog.NewJSONHandler(os.Stdout, nil) for machine-readable logs in production.
	reqLogger := logger.With("request_id", "abc-123") // attach context to every later line
	reqLogger.Info("handled request", "status", 200)

	for range *times {
		fmt.Println("Hello,", *name+"!", strings.Join(flag.Args(), " "))
	}

	// ---------- time ----------
	// time.Time is an instant; time.Duration is a length of time (an int64 of nanoseconds).
	d := 90*time.Minute + 30*time.Second
	fmt.Println(d, d.Hours(), d.Round(time.Hour), time.Duration(1500)*time.Millisecond)

	// Go formats dates with a REFERENCE TIME: Mon Jan 2 15:04:05 MST 2006 (1 2 3 4 5 6 7).
	// You write the layout by showing how that exact moment would look.
	t := time.Date(2026, time.December, 24, 18, 30, 0, 0, time.UTC)
	fmt.Println(t.Format("2006-01-02 15:04"), "|", t.Format(time.RFC3339), "|", t.Format("Mon 2 Jan 2006"))
	fmt.Println(t.Weekday(), t.YearDay(), t.Add(36*time.Hour).Format("2006-01-02 15:04"))
	parsed, err := time.Parse("2006-01-02", "2027-01-15")
	fmt.Println(parsed.Sub(t).Round(time.Hour), err)
	_, err = time.Parse("2006-01-02", "15/01/2027")
	fmt.Println("parse error:", err)

	// Zones: store and compare in UTC, convert only for display.
	if ams, err := time.LoadLocation("Europe/Amsterdam"); err == nil {
		fmt.Println(t.In(ams).Format("15:04 MST")) // needs tzdata on the machine (import _ "time/tzdata" to embed it)
	}

	// Measure elapsed time with a monotonic clock:
	start := time.Now()
	time.Sleep(20 * time.Millisecond)
	fmt.Println("took at least 20ms:", time.Since(start) >= 20*time.Millisecond)

	// Timers and tickers:
	tk := time.NewTicker(10 * time.Millisecond)
	defer tk.Stop()
	for i := 0; i < 3; i++ {
		<-tk.C
	}
	fmt.Println("3 ticks done")

	// Exit codes: a CLI should exit non-zero on failure so scripts can react.
	if *times < 0 {
		fmt.Fprintln(os.Stderr, "times must be >= 0")
		os.Exit(2)
	}
}

// TRY THIS
//   1. Run with -h to see the generated help text.
//   2. Run with -times=abc and see the parse error and exit status 2.
//   3. Switch to slog.NewJSONHandler and compare the output.
//   4. Build a binary and run it:   go build -o hello ./lessons/22_cli_time_slog && ./hello -name Ann
//      Cross-compile for Windows from Linux:  GOOS=windows GOARCH=amd64 go build -o hello.exe ./lessons/22_cli_time_slog
//
// That is the end of the lessons. NEXT: exercises/, then project-linkshort/.
