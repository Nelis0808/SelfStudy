// ============================================================
// Lesson 14 — Goroutines: cheap concurrent functions
//
// RUN: go run ./lessons/14_goroutines
//      go run -race ./lessons/14_goroutines     (the race detector — use it OFTEN)
//
// A goroutine is a function running concurrently, started with `go`.
// It costs a few KB of stack (not an OS thread's MB), so programs routinely
// run 100,000 of them. The Go runtime schedules them onto a few OS threads.
//
//     go doWork()          // returns immediately; doWork runs "on the side"
//
// CONCURRENCY IS NOT PARALLELISM: concurrency = structuring a program as
// independent tasks; parallelism = running them at the same time on several cores.
// Go gives you the first, and the runtime uses the cores for the second.
// ============================================================

package main

import (
	"fmt"
	"runtime"
	"sort"
	"sync"
	"time"
)

func worker(id int, wg *sync.WaitGroup) {
	defer wg.Done() // tell the WaitGroup "I'm finished" — even on early return
	time.Sleep(10 * time.Millisecond)
	fmt.Println("worker", id, "done")
}

func main() {
	fmt.Println("CPU cores available:", runtime.NumCPU(), "| GOMAXPROCS:", runtime.GOMAXPROCS(0))

	// ---------- the mistake everyone makes first ----------
	go fmt.Println("this may NEVER print: main can return before the goroutine runs")
	// When main returns the whole program exits, killing every goroutine.

	// ---------- sync.WaitGroup: wait for a group of goroutines ----------
	var wg sync.WaitGroup
	for i := 1; i <= 3; i++ {
		wg.Add(1) // BEFORE starting the goroutine
		go worker(i, &wg)
	}
	wg.Wait() // blocks until the counter is back to 0
	fmt.Println("all workers finished")
	// (Order of the three "done" lines is not guaranteed; they sleep the same time.)

	// Go 1.25 adds wg.Go(func(){...}); on older versions use Add/Done as above.

	// ---------- goroutines and closures ----------
	// Since Go 1.22 each loop iteration has its own i, so this is correct:
	results := make([]int, 5)
	var wg2 sync.WaitGroup
	for i := range 5 {
		wg2.Add(1)
		go func() {
			defer wg2.Done()
			results[i] = i * i // each goroutine writes its OWN slot: no race
		}()
	}
	wg2.Wait()
	fmt.Println("squares:", results)

	// ---------- many goroutines are cheap ----------
	var wg3 sync.WaitGroup
	var mu sync.Mutex
	total := 0
	start := time.Now()
	for i := range 10_000 {
		wg3.Add(1)
		go func() {
			defer wg3.Done()
			mu.Lock() // protect the shared variable (lesson 16)
			total += i
			mu.Unlock()
		}()
	}
	wg3.Wait()
	fmt.Println("sum of 0..9999 =", total, "| 10,000 goroutines finished in under a second:", time.Since(start) < time.Second)

	// ---------- collecting results in an order-independent way ----------
	out := make(chan string, 3) // channels come in lesson 15
	for _, name := range []string{"c", "a", "b"} {
		go func() { out <- "hello " + name }()
	}
	var got []string
	for range 3 {
		got = append(got, <-out)
	}
	sort.Strings(got) // goroutines finish in any order, so sort for stable output
	fmt.Println(got)

	// ---------- a panic in ANY goroutine crashes the whole program ----------
	// Recover inside the goroutine if it must not take everything down.
	var wg4 sync.WaitGroup
	wg4.Add(1)
	go func() {
		defer wg4.Done()
		defer func() {
			if r := recover(); r != nil {
				fmt.Println("recovered in goroutine:", r)
			}
		}()
		var m map[string]int
		m["x"] = 1 // panics: assignment to entry in nil map
	}()
	wg4.Wait()
}

// RULES OF THUMB
//   * Every goroutine you start must have a way to STOP (done channel, context: lesson 17).
//     A goroutine that blocks forever is a leak.
//   * Don't share memory by guessing — either protect it (mutex) or communicate (channels).
//   * Run `go test -race ./...` and `go run -race` while developing.
//
// TRY THIS
//   1. Remove wg.Wait() and observe that "done" lines vanish.
//   2. Remove the mutex in the 10,000-goroutine block and run with -race. Read the report.
//   3. Print runtime.NumGoroutine() before and after wg3.Wait().
//
// NEXT: lesson 15 — channels.
