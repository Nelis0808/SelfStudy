// ============================================================
// Lesson 05 — Pointers and value semantics
//
// RUN: go run ./lessons/05_pointers
//
// Go has pointers, but they are tame: no pointer arithmetic, and the garbage
// collector frees memory when nothing points to it. You never call free/delete.
//
// The key rule: Go passes EVERYTHING BY VALUE. A function gets a copy of each
// argument. If you want the function to change the original, pass a pointer.
// ============================================================

package main

import "fmt"

type Point struct{ X, Y int }

func incrementValue(n int)    { n++ }       // changes a copy
func incrementPointer(n *int) { *n++ }      // changes the original through the pointer
func movePointer(p *Point)    { p.X += 10 } // p.X is shorthand for (*p).X
func moveValue(p Point) Point { p.X += 10; return p }

func main() {
	x := 5
	p := &x                     // & = "address of"; p has type *int
	fmt.Println(x, *p, p == &x) // * on a pointer = "the value it points to"

	*p = 9 // write through the pointer
	fmt.Println("x is now", x)

	// By value vs by pointer
	n := 1
	incrementValue(n)
	fmt.Println("after incrementValue:", n) // still 1
	incrementPointer(&n)
	fmt.Println("after incrementPointer:", n) // 2

	pt := Point{1, 2}
	moveValue(pt)
	fmt.Println("after moveValue:", pt) // unchanged
	movePointer(&pt)
	fmt.Println("after movePointer:", pt) // X changed

	// The zero value of a pointer is nil. Dereferencing nil PANICS.
	var np *Point
	fmt.Println("nil pointer:", np == nil)
	// fmt.Println(np.X) // panic: invalid memory address or nil pointer dereference

	// new(T) allocates a zeroed T and returns *T. &T{...} is more common:
	a := new(int)
	b := &Point{X: 3, Y: 4}
	fmt.Println(*a, *b, b.X)

	// Escape analysis: returning a pointer to a local variable is SAFE in Go.
	// The compiler moves it to the heap for you (in C this would be a bug).
	q := makePoint()
	fmt.Println("from heap:", *q)

	// Struct values are copied on assignment; pointers share:
	c1 := Point{1, 1}
	c2 := c1 // copy
	c2.X = 99
	d1 := &Point{1, 1}
	d2 := d1 // same Point
	d2.X = 99
	fmt.Println("copy:", c1, c2, " shared:", *d1, *d2)

	// When to use a pointer? (1) the function must modify the original,
	// (2) the value is large and copying is wasteful, (3) you need "no value" (nil).
	// Otherwise plain values are simpler and safer — Go programmers lean that way.
}

func makePoint() *Point {
	local := Point{7, 8}
	return &local
}

// TRY THIS
//   1. Uncomment the nil dereference and read the panic.
//   2. Write `func swap(a, b *int)` that swaps two ints through pointers.
//   3. Run `go build -gcflags=-m ./lessons/05_pointers 2>&1 | grep escape` to see
//      which variables the compiler moved to the heap.
//
// NEXT: lesson 06 — arrays and slices.
