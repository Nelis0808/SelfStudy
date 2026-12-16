// ============================================================
// Lesson 02 — Variables, types, constants and zero values
//
// RUN: go run ./lessons/02_variables_types
//
// Go is statically typed: every variable has one type, fixed at compile time.
// But you rarely write it, because Go infers it.
// ============================================================

package main

import (
	"fmt"
	"math"
)

// Package-level declarations use var / const (the := shortcut only works inside functions).
const Pi2 = math.Pi * 2 // an untyped constant: evaluated at compile time

// iota counts up inside a const block — Go's way of making an enum.
type Weekday int

const (
	Sunday  Weekday = iota // 0
	Monday                 // 1
	Tuesday                // 2
)

// A method on a type: lets Weekday print nicely. (Methods come in lesson 09.)
func (d Weekday) String() string {
	return [...]string{"Sunday", "Monday", "Tuesday"}[d]
}

func main() {
	// ---------- three ways to declare ----------
	var a int = 10 // full form
	var b = 20     // type inferred (int)
	c := 30        // short form: declare + infer. Only inside functions.
	fmt.Println(a, b, c)

	// ---------- the basic types ----------
	var (
		i   int     = -7   // int is 32 or 64 bits, depending on the machine
		u   uint8   = 255  // unsigned 8-bit: 0..255
		f   float64 = 3.14 // use float64 by default
		ok  bool    = true
		s   string  = "héllo" // immutable UTF-8 text
		r   rune    = 'é'     // rune = a single Unicode character (alias of int32)
		by  byte    = 'A'     // byte = uint8, one raw byte
		cpx         = 1 + 2i  // complex128 — rarely needed
	)
	fmt.Println(i, u, f, ok, s, r, by, cpx)
	fmt.Printf("%T %T %T %T\n", i, f, r, by)

	// ---------- zero values: nothing is ever "uninitialised" ----------
	// A variable declared without a value gets the zero value of its type.
	// (In C this is garbage; in Java only fields get defaults.)
	var zi int
	var zf float64
	var zs string
	var zb bool
	var zp *int
	var zsl []int
	var zm map[string]int
	fmt.Printf("zero values: %d %v %q %v %v %v %v\n", zi, zf, zs, zb, zp, zsl, zm)
	// -> 0 0 "" false <nil> [] map[]

	// ---------- NO implicit conversions ----------
	x := 7
	y := 2.5
	// z := x * y         // ERROR: mismatched types int and float64. Uncomment to see.
	z := float64(x) * y // convert explicitly: T(value)
	fmt.Println("z =", z)
	fmt.Println("integer division:", 7/2, "remainder:", 7%2, "float division:", 7.0/2)

	// Converting a float VARIABLE to int truncates toward zero; no rounding.
	// (int(3.99) with a constant does not compile at all: Go refuses lossy constants.)
	g := 3.99 // a variable (not a constant), so the conversion is allowed
	fmt.Println(int(g), int(-g), int(math.Round(g)))

	// ---------- overflow wraps around silently (no exception) ----------
	var small uint8 = 250
	small += 10
	fmt.Println("250+10 in uint8 =", small) // 4

	// ---------- floating point is inexact ----------
	// (With constants Go computes 0.1+0.2 exactly at compile time, so use variables to see it.)
	p1, p2 := 0.1, 0.2
	fmt.Println(p1+p2 == 0.3, math.Abs((p1+p2)-0.3) < 1e-9, p1+p2) // false true 0.30000000000000004

	// ---------- constants and iota ----------
	fmt.Printf("%.4f  %v  %d  %v\n", Pi2, Monday, Monday, Tuesday)

	// ---------- shadowing: := in an inner block creates a NEW variable ----------
	n := 1
	if true {
		n := 2 // a different n; the outer one is untouched
		_ = n
	}
	fmt.Println("outer n still", n)

	// The blank identifier _ throws a value away (needed because unused variables are errors).
	_, second := 1, 2
	fmt.Println(second)
}

// TRY THIS
//   1. Uncomment the `z := x * y` line and read the error message.
//   2. Add `Wednesday` to the const block and to String().
//   3. Print math.MaxInt64 and math.MaxInt64+1 (hint: the second does not compile;
//      constants are checked, variables wrap).
//
// NEXT: lesson 03 — if, for, switch.
