// ============================================================
// Lesson 16 — Shared state: Mutex, RWMutex, atomic, Once and the race detector
//
// RUN: go run ./lessons/16_sync_race            (the safe versions)
//      go run -race ./lessons/16_sync_race racy (see the race detector catch a bug)
//
// A DATA RACE = two goroutines touch the same memory at the same time and at
// least one of them writes. The result is undefined: lost updates, corrupted
// maps, crashes that appear once a week in production.
//
// Two cures: (1) don't share (give each goroutine its own data, send results
// over a channel), or (2) protect the shared data with a lock.
// ============================================================

package main

import (
	"fmt"
	"os"
	"sync"
	"sync/atomic"
)

// ---------- Mutex: only one goroutine inside the locked section ----------
type SafeCounter struct {
	mu sync.Mutex // convention: put the mutex right above the data it guards
	n  map[string]int
}

func (c *SafeCounter) Inc(key string) {
	c.mu.Lock()
	defer c.mu.Unlock() // defer guarantees the unlock, even if the code below panics
	c.n[key]++
}

func (c *SafeCounter) Get(key string) int {
	c.mu.Lock()
	defer c.mu.Unlock()
	return c.n[key]
}

// ---------- RWMutex: many readers OR one writer ----------
type Cache struct {
	mu   sync.RWMutex
	data map[string]string
}

func (c *Cache) Get(k string) (string, bool) {
	c.mu.RLock() // shared lock: any number of readers at once
	defer c.mu.RUnlock()
	v, ok := c.data[k]
	return v, ok
}

func (c *Cache) Set(k, v string) {
	c.mu.Lock() // exclusive lock
	defer c.mu.Unlock()
	c.data[k] = v
}

func runRacy() {
	// DELIBERATELY BROKEN: `count++` is read, add, write — three steps, not one.
	count := 0
	var wg sync.WaitGroup
	for range 1000 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			count++ // DATA RACE
		}()
	}
	wg.Wait()
	fmt.Println("racy count (should be 1000, often is not):", count)
}

func main() {
	if len(os.Args) > 1 && os.Args[1] == "racy" {
		runRacy()
		return
	}

	// ---------- mutex-protected counter ----------
	c := SafeCounter{n: map[string]int{}}
	var wg sync.WaitGroup
	for range 1000 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			c.Inc("hits")
		}()
	}
	wg.Wait()
	fmt.Println("mutex counter:", c.Get("hits")) // always 1000

	// ---------- atomic: lock-free for single numbers ----------
	var ops atomic.Int64 // Go 1.19+ typed atomics
	var wg2 sync.WaitGroup
	for range 1000 {
		wg2.Add(1)
		go func() {
			defer wg2.Done()
			ops.Add(1)
		}()
	}
	wg2.Wait()
	fmt.Println("atomic counter:", ops.Load())

	// ---------- sync.Once: run something exactly once, even from many goroutines ----------
	var once sync.Once
	var wg3 sync.WaitGroup
	initCalls := atomic.Int32{}
	for range 5 {
		wg3.Add(1)
		go func() {
			defer wg3.Done()
			once.Do(func() { initCalls.Add(1) })
		}()
	}
	wg3.Wait()
	fmt.Println("init ran", initCalls.Load(), "time(s)")

	// sync.OnceValue (Go 1.21): lazy, cached computation
	expensive := sync.OnceValue(func() int { fmt.Println("computing once..."); return 42 })
	fmt.Println(expensive(), expensive())

	// ---------- RWMutex cache ----------
	cache := &Cache{data: map[string]string{}}
	cache.Set("lang", "Go")
	v, ok := cache.Get("lang")
	fmt.Println(v, ok)

	// ---------- sync.Map and sync.Pool exist, but use them last ----------
	// sync.Map suits "write once, read many" or disjoint keys; a plain map + mutex is clearer elsewhere.
	// sync.Pool reuses temporary objects (e.g. buffers) to reduce garbage-collector work.
	var sm sync.Map
	sm.Store("a", 1)
	val, _ := sm.Load("a")
	fmt.Println("sync.Map:", val)
}

// RULES
//   * Lock, then `defer Unlock()` on the next line.
//   * Never copy a Mutex after first use (pass structs that contain one by POINTER; `go vet` checks).
//   * Keep critical sections small; never call unknown code or block while holding a lock.
//   * Locks are not re-entrant: locking twice in one goroutine deadlocks.
//   * Run tests with `go test -race ./...`.
//
// TRY THIS
//   1. Run `go run -race ./lessons/16_sync_race racy` and read the "WARNING: DATA RACE" report:
//      it tells you the two goroutines and the exact lines.
//   2. Run the racy version without -race several times: does the count change?
//   3. Implement exercise 15 (SafeCounter) yourself.
//
// NEXT: lesson 17 — context: cancellation and timeouts.
