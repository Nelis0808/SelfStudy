// ============================================================
// Lesson 04 — Functions: multiple returns, variadics, closures, defer
//
// RUN: go run ./lessons/04_functions
// ============================================================

package main

import (
	"fmt"
	"strings"
)

// Types come AFTER names. Return type after the parameter list.
func add(a int, b int) int { return a + b }

// Same-typed parameters can share a type: (a, b int).
func mul(a, b int) int { return a * b }

// Multiple return values are idiomatic Go. The most common use: (result, error).
func divide(a, b float64) (float64, error) {
	if b == 0 {
		return 0, fmt.Errorf("cannot divide %v by zero", a)
	}
	return a / b, nil
}

// Named results act like variables declared at the top; a bare `return` returns them.
// Use sparingly: fine for short functions, confusing for long ones.
func minMax(xs []int) (lo, hi int) {
	lo, hi = xs[0], xs[0]
	for _, x := range xs[1:] {
		lo = min(lo, x) // min and max are built in since Go 1.21
		hi = max(hi, x)
	}
	return
}

// Variadic: zero or more ints arrive as a slice.
func sum(nums ...int) int {
	total := 0
	for _, n := range nums {
		total += n
	}
	return total
}

// Functions are values: store them, pass them, return them.
func apply(xs []int, f func(int) int) []int {
	out := make([]int, 0, len(xs))
	for _, x := range xs {
		out = append(out, f(x))
	}
	return out
}

// A closure captures variables from where it was created.
func counter() func() int {
	n := 0
	return func() int {
		n++ // this n lives on after counter() returned
		return n
	}
}

// defer + named result: a deferred function can change what is returned.
func safeDivide(a, b int) (result int, err error) {
	defer func() {
		if r := recover(); r != nil { // recover turns a panic into a value
			err = fmt.Errorf("recovered: %v", r)
		}
	}()
	return a / b, nil // integer division by zero PANICS at run time
}

func main() {
	fmt.Println(add(2, 3), mul(4, 5))

	// The (value, err) pattern — you will write this thousands of times:
	if q, err := divide(10, 4); err != nil {
		fmt.Println("error:", err)
	} else {
		fmt.Println("10/4 =", q)
	}
	if _, err := divide(1, 0); err != nil {
		fmt.Println("error:", err)
	}

	lo, hi := minMax([]int{4, 9, -2, 7})
	fmt.Println("min", lo, "max", hi)

	fmt.Println(sum(), sum(1, 2, 3))
	nums := []int{10, 20, 30}
	fmt.Println(sum(nums...)) // ... spreads a slice into a variadic call

	fmt.Println(apply([]int{1, 2, 3}, func(x int) int { return x * x })) // anonymous function

	c1, c2 := counter(), counter() // each has its own private n
	fmt.Println(c1(), c1(), c1(), c2())

	// Methods of a function type: strings.Map takes a func(rune) rune.
	fmt.Println(strings.Map(func(r rune) rune {
		if r == 'a' {
			return 'A'
		}
		return r
	}, "banana"))

	fmt.Println(safeDivide(7, 2))
	fmt.Println(safeDivide(7, 0))

	// Loop variables and closures: since Go 1.22 every iteration gets its OWN i.
	var fs []func() int
	for i := range 3 {
		fs = append(fs, func() int { return i })
	}
	fmt.Println(fs[0](), fs[1](), fs[2]()) // 0 1 2  (in Go <= 1.21 this printed 3 3 3!)
}

// A note on panic: panic is for programmer errors (index out of range, nil map write),
// NOT for normal failures. Normal failures are returned as `error` values (lesson 11).
//
// TRY THIS
//   1. Write `func swap(a, b string) (string, string)` and call it: x, y = swap(x, y).
//   2. Make counter() take a step: counter(step int).
//   3. Call minMax on an empty slice and read the panic message.
//
// NEXT: lesson 05 — pointers.
