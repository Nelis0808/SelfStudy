// ============================================================
// Lesson 18 — Concurrency patterns: worker pool, fan-out/fan-in, errgroup-style
//
// RUN: go run ./lessons/18_concurrency_patterns
//
// Building blocks from lessons 14–17, combined into the patterns you will meet
// in real programs.
// ============================================================

package main

import (
	"context"
	"errors"
	"fmt"
	"sort"
	"sync"
	"time"
)

// ---------- 1. Worker pool: N workers consume jobs from one channel ----------
type Job struct {
	ID int
	N  int
}
type Result struct {
	JobID int
	Value int
}

func worker(jobs <-chan Job, results chan<- Result, wg *sync.WaitGroup) {
	defer wg.Done()
	for j := range jobs { // ends when jobs is closed and drained
		time.Sleep(5 * time.Millisecond) // pretend to work
		results <- Result{JobID: j.ID, Value: j.N * j.N}
	}
}

func workerPool(inputs []int, workers int) []Result {
	jobs := make(chan Job)
	results := make(chan Result)

	var wg sync.WaitGroup
	for range workers {
		wg.Add(1)
		go worker(jobs, results, &wg)
	}

	// Feed jobs from a separate goroutine so we can start reading results at once.
	go func() {
		defer close(jobs)
		for i, n := range inputs {
			jobs <- Job{ID: i, N: n}
		}
	}()

	// Close `results` once every worker is done, so the loop below can end.
	go func() {
		wg.Wait()
		close(results)
	}()

	var out []Result
	for r := range results {
		out = append(out, r)
	}
	sort.Slice(out, func(i, j int) bool { return out[i].JobID < out[j].JobID }) // restore order
	return out
}

// ---------- 2. Fan-in: merge several channels into one ----------
func merge[T any](chans ...<-chan T) <-chan T {
	out := make(chan T)
	var wg sync.WaitGroup
	for _, c := range chans {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for v := range c {
				out <- v
			}
		}()
	}
	go func() { wg.Wait(); close(out) }()
	return out
}

func gen(vals ...int) <-chan int {
	c := make(chan int)
	go func() {
		defer close(c)
		for _, v := range vals {
			c <- v
		}
	}()
	return c
}

// ---------- 3. Run tasks concurrently; first error cancels the rest ----------
// (This is what golang.org/x/sync/errgroup does; here it is ~20 lines of stdlib.)
type Group struct {
	wg     sync.WaitGroup
	once   sync.Once
	err    error
	cancel context.CancelFunc
}

func NewGroup(ctx context.Context) (*Group, context.Context) {
	ctx, cancel := context.WithCancel(ctx)
	return &Group{cancel: cancel}, ctx
}

func (g *Group) Go(f func() error) {
	g.wg.Add(1)
	go func() {
		defer g.wg.Done()
		if err := f(); err != nil {
			g.once.Do(func() { // remember only the FIRST error
				g.err = err
				g.cancel()
			})
		}
	}()
}

func (g *Group) Wait() error {
	g.wg.Wait()
	g.cancel()
	return g.err
}

// ---------- 4. Semaphore: limit concurrency with a buffered channel ----------
func limited(tasks, maxParallel int) (peak int) {
	sem := make(chan struct{}, maxParallel)
	var mu sync.Mutex
	running := 0
	var wg sync.WaitGroup
	for range tasks {
		wg.Add(1)
		go func() {
			defer wg.Done()
			sem <- struct{}{}        // acquire (blocks when full)
			defer func() { <-sem }() // release
			mu.Lock()
			running++
			peak = max(peak, running)
			mu.Unlock()
			time.Sleep(5 * time.Millisecond)
			mu.Lock()
			running--
			mu.Unlock()
		}()
	}
	wg.Wait()
	return peak
}

func main() {
	fmt.Println("worker pool:", workerPool([]int{1, 2, 3, 4, 5, 6, 7, 8}, 3))

	var merged []int
	for v := range merge(gen(1, 2, 3), gen(10, 20), gen(100)) {
		merged = append(merged, v)
	}
	sort.Ints(merged)
	fmt.Println("fan-in merged:", merged)

	g, ctx := NewGroup(context.Background())
	for i := range 4 {
		g.Go(func() error {
			if i == 2 {
				return fmt.Errorf("task %d failed", i)
			}
			select {
			case <-time.After(time.Second):
				return nil
			case <-ctx.Done(): // the failure of task 2 cancelled us
				return nil
			}
		})
	}
	start := time.Now()
	err := g.Wait()
	fmt.Println("group error:", err, "| returned quickly:", time.Since(start) < 500*time.Millisecond, "| cancelled:", errors.Is(ctx.Err(), context.Canceled))

	peak := limited(20, 4)
	fmt.Println("peak concurrency never above 4:", peak <= 4)
}

// WHICH PATTERN WHEN?
//   worker pool  — many similar jobs, bounded number of workers (CPU or API limits)
//   fan-out/in   — split a stream across goroutines, then recombine
//   errgroup     — "do these things in parallel; stop everything on the first error"
//   semaphore    — limit simultaneous use of a resource (connections, file handles)
//
// TRY THIS
//   1. Change workers from 3 to 1 and 8, and time it with time.Now()/time.Since.
//   2. Make a job fail and send the error through the Result struct.
//   3. Add a context to workerPool so a cancel stops the feeding goroutine.
//
// NEXT: lesson 19 — testing (a package with its own tests).
