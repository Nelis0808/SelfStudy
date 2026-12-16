// ============================================================
// Lesson 15 — Channels and select
//
// RUN: go run ./lessons/15_channels
//
// "Don't communicate by sharing memory; share memory by communicating."
//
// A channel is a typed pipe between goroutines:
//     ch := make(chan int)   // unbuffered: send and receive meet ("rendezvous")
//     ch <- 42               // send   (blocks until someone receives)
//     v := <-ch              // receive (blocks until someone sends)
// ============================================================

package main

import (
	"fmt"
	"time"
)

// A producer sends values and CLOSES the channel when it has no more.
func produce(n int) <-chan int { // <-chan int = receive-only view (the caller can't send)
	ch := make(chan int)
	go func() {
		defer close(ch) // only the SENDER closes
		for i := 1; i <= n; i++ {
			ch <- i
		}
	}()
	return ch
}

// A stage in a pipeline: reads from in, writes squares to out.
func square(in <-chan int) <-chan int {
	out := make(chan int)
	go func() {
		defer close(out)
		for v := range in { // range over a channel ends when it is closed
			out <- v * v
		}
	}()
	return out
}

func main() {
	// ---------- unbuffered: sender and receiver synchronise ----------
	ch := make(chan string)
	go func() { ch <- "ping" }()
	fmt.Println(<-ch)

	// ---------- buffered: a queue with capacity ----------
	buf := make(chan int, 2)
	buf <- 1
	buf <- 2 // does not block: there is room
	// buf <- 3  // would block forever here (deadlock): buffer full, nobody receiving
	fmt.Println(len(buf), cap(buf), <-buf, <-buf)

	// ---------- close and range ----------
	for v := range produce(3) {
		fmt.Print(v, " ")
	}
	fmt.Println()

	v, ok := <-produce(0) // receiving from a closed, empty channel returns (zero, false)
	fmt.Println(v, ok)

	// ---------- a pipeline: produce -> square -> print ----------
	for s := range square(square(produce(4))) { // 1,2,3,4 -> ^2 -> ^2
		fmt.Print(s, " ")
	}
	fmt.Println()

	// ---------- select: wait on several channels at once ----------
	fast := make(chan string)
	slow := make(chan string)
	go func() { time.Sleep(10 * time.Millisecond); fast <- "fast" }()
	go func() { time.Sleep(200 * time.Millisecond); slow <- "slow" }()
	select {
		case m := <-fast:
			fmt.Println("first:", m)
		case m := <-slow:
			fmt.Println("first:", m)
	}

	// ---------- timeout with select ----------
	never := make(chan int)
	select {
		case <-never:
			fmt.Println("got a value")
		case <-time.After(50 * time.Millisecond):
			fmt.Println("timeout after 50ms")
	}

	// ---------- non-blocking try with default ----------
	select {
		case m := <-slow:
			fmt.Println("got", m)
		default:
			fmt.Println("nothing ready right now")
	}

	// ---------- a done channel to stop a goroutine ----------
	done := make(chan struct{})
	ticks := make(chan int)
	go func() {
		defer close(ticks)
		for i := 0; ; i++ {
			select {
				case ticks <- i:
				case <-done:
					return // told to stop
			}
		}
	}()
	fmt.Println(<-ticks, <-ticks, <-ticks)
	close(done) // broadcast "stop" to everyone listening
	time.Sleep(10 * time.Millisecond)

	// ---------- fan-out / fan-in is lesson 18 ----------

	// ---------- sending to a closed channel panics; nil channels block forever ----------
}

// CHANNEL RULES (memorise these)
//   * Send on a closed channel      -> panic.
//   * Receive from a closed channel -> returns the zero value immediately (ok == false).
//   * Close a closed channel        -> panic. Only the sender closes, never the receiver.
//   * Send/receive on a nil channel -> blocks forever (useful inside select to "disable" a case).
//   * A deadlock ("all goroutines are asleep") is detected and reported by the runtime.
//
// Channels vs mutexes: channels move OWNERSHIP of data between goroutines and
// express pipelines; mutexes protect state that several goroutines touch (lesson 16).
//
// TRY THIS
//   1. Uncomment `buf <- 3` and read the deadlock message.
//   2. Add a third stage `addOne` to the pipeline.
//   3. Write generate(n) <-chan int (exercise 14) for Fibonacci numbers.
//
// NEXT: lesson 16 — mutexes, atomics and the race detector.
