// ============================================================
// Lesson 13 — Iterators: range over functions (Go 1.23+)
//
// RUN: go run ./lessons/13_iterators
//
// Since Go 1.23 `for ... range` also works over FUNCTIONS. An iterator is a
// function that calls a `yield` callback once per element. This lets any
// collection (a tree, a database cursor, a generated sequence) be walked with a
// plain `for` loop — lazily, with no slice allocated.
//
//   iter.Seq[V]      func(yield func(V) bool)        -> for v := range seq
//   iter.Seq2[K, V]  func(yield func(K, V) bool)     -> for k, v := range seq
//
// `yield` returns false when the loop body did `break`: the iterator MUST stop.
// ============================================================

package main

import (
	"fmt"
	"iter"
	"maps"
	"slices"
	"strings"
)

// A sequence generated on demand: the first n Fibonacci numbers.
func Fib(n int) iter.Seq[int] {
	return func(yield func(int) bool) {
		a, b := 0, 1
		for range n {
			if !yield(a) {
				return // the caller broke out of the loop: stop
			}
			a, b = b, a+b
		}
	}
}

// An infinite sequence is fine because it is lazy; the consumer decides when to stop.
func Naturals() iter.Seq[int] {
	return func(yield func(int) bool) {
		for i := 0; ; i++ {
			if !yield(i) {
				return
			}
		}
	}
}

// Adapters: functions that take an iterator and return a new one.
func FilterSeq[V any](seq iter.Seq[V], keep func(V) bool) iter.Seq[V] {
	return func(yield func(V) bool) {
		for v := range seq {
			if keep(v) && !yield(v) {
				return
			}
		}
	}
}

func Take[V any](seq iter.Seq[V], n int) iter.Seq[V] {
	return func(yield func(V) bool) {
		if n <= 0 {
			return
		}
		i := 0
		for v := range seq {
			if !yield(v) {
				return
			}
			i++
			if i == n {
				return
			}
		}
	}
}

// Seq2 yields pairs: here (index, word) like enumerate in Python.
func Enumerate[V any](xs []V) iter.Seq2[int, V] {
	return func(yield func(int, V) bool) {
		for i, x := range xs {
			if !yield(i, x) {
				return
			}
		}
	}
}

// A custom collection that offers iteration:
type Tree struct {
	Left, Right *Tree
	Val         int
}

// In-order traversal as an iterator — recursion + yield.
func (t *Tree) All() iter.Seq[int] {
	return func(yield func(int) bool) {
		t.walk(yield)
	}
}

func (t *Tree) walk(yield func(int) bool) bool {
	if t == nil {
		return true
	}
	return t.Left.walk(yield) && yield(t.Val) && t.Right.walk(yield)
}

func main() {
	for v := range Fib(10) {
		fmt.Print(v, " ")
	}
	fmt.Println()

	// Lazy + infinite: take the first 5 even numbers.
	evens := FilterSeq(Naturals(), func(n int) bool { return n%2 == 0 })
	for v := range Take(evens, 5) {
		fmt.Print(v, " ")
	}
	fmt.Println()

	for i, w := range Enumerate([]string{"a", "b", "c"}) {
		fmt.Print(i, "=", w, " ")
	}
	fmt.Println()

	// `break` inside the loop stops the iterator cleanly (yield returns false).
	for v := range Fib(100) {
		if v > 50 {
			break
		}
		fmt.Print(v, " ")
	}
	fmt.Println()

	tree := &Tree{Val: 5, Left: &Tree{Val: 2, Left: &Tree{Val: 1}}, Right: &Tree{Val: 8}}
	fmt.Println(slices.Collect(tree.All())) // Collect gathers an iterator into a slice

	// ---------- iterators in the standard library ----------
	m := map[string]int{"b": 2, "a": 1}
	fmt.Println(slices.Sorted(maps.Keys(m))) // maps.Keys/Values return iterators
	fmt.Println(slices.Collect(maps.Values(map[string]int{"x": 7})))
	for i, v := range slices.All([]string{"x", "y"}) { // slices.All yields (index, value)
		fmt.Print(i, v, " ")
	}
	fmt.Println()
	for part := range strings.SplitSeq("a,b,c", ",") { // Go 1.24: lazy split
		fmt.Print("[", part, "]")
	}
	fmt.Println()
	for _, chunk := range slices.Collect(slices.Chunk([]int{1, 2, 3, 4, 5}, 2)) {
		fmt.Print(chunk)
	}
	fmt.Println()

	// ---------- pull-style: iter.Pull turns an iterator into next()/stop() ----------
	next, stop := iter.Pull(Fib(5))
	defer stop() // always call stop to release resources
	a, _ := next()
	b, _ := next()
	fmt.Println("pulled:", a, b)
}

// WHY CARE?
//   Before iterators you either built a whole slice first (memory) or exposed a
//   channel + goroutine (heavy and easy to leak). Iterators are plain functions:
//   cheap, lazy and leak-free.
//
// TRY THIS
//   1. Write `Map[V, U any](seq iter.Seq[V], f func(V) U) iter.Seq[U]` and chain it with Take.
//   2. Make Fib infinite (no n) and get the first 10 values using Take.
//   3. Add a `Backward()` method to Tree that yields values in descending order.
//
// NEXT: lesson 14 — goroutines (Go's superpower).
