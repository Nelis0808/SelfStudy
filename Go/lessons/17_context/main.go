// ============================================================
// Lesson 17 — context: cancellation, timeouts and request-scoped values
//
// RUN: go run ./lessons/17_context
//
// Problem: you start work (an HTTP call, a database query, a pipeline of
// goroutines) and then the user hits "cancel", or a deadline passes. How do you
// tell ALL the work to stop and free its resources?
//
// Answer: pass a context.Context as the FIRST parameter of every function that
// might block. It carries a "Done" channel that closes on cancellation.
// It is the standard in net/http, database/sql and every serious Go library.
// ============================================================

package main

import (
	"context"
	"errors"
	"fmt"
	"sync"
	"time"
)

// A function that honours cancellation: it checks ctx.Done() while it works.
func slowOperation(ctx context.Context, d time.Duration) (string, error) {
	select {
		case <-time.After(d): // the "work"
			return "finished", nil
		case <-ctx.Done(): // cancelled or timed out
			return "", ctx.Err() // context.Canceled or context.DeadlineExceeded
	}
}

// A worker that loops until it is told to stop.
func ticker(ctx context.Context, name string, wg *sync.WaitGroup, out chan<- string) {
	defer wg.Done()
	for i := 0; ; i++ {
		select {
			case <-ctx.Done():
				out <- name + " stopped: " + ctx.Err().Error()
				return
			case <-time.After(20 * time.Millisecond):
		}
	}
}

type ctxKey string // use your own key type to avoid collisions

func main() {
	// ---------- the root contexts ----------
	// context.Background(): the empty top-level context (main, tests, servers).
	// context.TODO():       a placeholder when you haven't wired a context yet.
	root := context.Background()

	// ---------- WithTimeout ----------
	ctx, cancel := context.WithTimeout(root, 50*time.Millisecond)
	defer cancel() // ALWAYS call cancel to release resources (go vet checks this)

	res, err := slowOperation(ctx, 10*time.Millisecond)
	fmt.Println("fast op:", res, err)

	res, err = slowOperation(ctx, time.Second)
	fmt.Println("slow op:", res, err, "| deadline exceeded:", errors.Is(err, context.DeadlineExceeded))

	// ---------- WithCancel: stop a group of goroutines ----------
	ctx2, cancel2 := context.WithCancel(root)
	var wg sync.WaitGroup
	out := make(chan string, 2)
	wg.Add(2)
	go ticker(ctx2, "A", &wg, out)
	go ticker(ctx2, "B", &wg, out)
	time.Sleep(50 * time.Millisecond)
	cancel2() // tells BOTH goroutines (and everything derived from ctx2) to stop
	wg.Wait()
	close(out)
	n := 0
	for msg := range out {
		n++
		_ = msg
	}
	fmt.Println("goroutines stopped by cancel:", n)

	// ---------- contexts form a tree: cancelling a parent cancels all children ----------
	parent, cancelParent := context.WithCancel(root)
	child, cancelChild := context.WithTimeout(parent, time.Hour)
	defer cancelChild()
	cancelParent()
	<-child.Done()
	fmt.Println("child error after parent cancel:", child.Err())

	// ---------- WithCancelCause (Go 1.20): say WHY ----------
	ctx3, cancel3 := context.WithCancelCause(root)
	cancel3(errors.New("user pressed stop"))
	fmt.Println(ctx3.Err(), "| cause:", context.Cause(ctx3))

	// ---------- WithValue: request-scoped data (use sparingly) ----------
	// Good for: request id, auth user, trace id.   Bad for: optional function parameters.
	ctx4 := context.WithValue(root, ctxKey("requestID"), "req-123")
	if id, ok := ctx4.Value(ctxKey("requestID")).(string); ok {
		fmt.Println("request id:", id)
	}

	// ---------- AfterFunc (Go 1.21): run cleanup when a context ends ----------
	ctx5, cancel5 := context.WithCancel(root)
	done := make(chan struct{})
	context.AfterFunc(ctx5, func() { fmt.Println("cleanup ran"); close(done) })
	cancel5()
	<-done
}

// CONVENTIONS
//   * ctx is the FIRST parameter and is named ctx:  func Fetch(ctx context.Context, url string) error
//   * Do not store a Context inside a struct; pass it down the call chain.
//   * Never pass a nil Context.
//   * The code that creates a context with a cancel function is responsible for calling cancel.
//
// TRY THIS
//   1. Change the timeout to 5ms and watch the "fast op" fail too.
//   2. Print time.Since(start) around the slow operation to confirm it stopped at ~50ms, not 1s.
//   3. Look at net/http: http.NewRequestWithContext(ctx, ...) — lesson 21 uses it.
//
// NEXT: lesson 18 — concurrency patterns.
