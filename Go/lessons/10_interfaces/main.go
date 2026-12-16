// ============================================================
// Lesson 10 — Interfaces: Go's way of polymorphism
//
// RUN: go run ./lessons/10_interfaces
//
// An interface is a SET OF METHODS. Any type that has those methods satisfies
// the interface automatically — you never write "implements". This is called
// structural (or implicit) typing, and it is the heart of Go design:
//
//     "Accept interfaces, return structs."
//
// Compare: Java needs `class X implements Y`; Python uses duck typing at run
// time; Go checks the duck at COMPILE time.
// ============================================================

package main

import (
	"fmt"
	"math"
	"sort"
	"strings"
)

type Shape interface {
	Area() float64
	Perimeter() float64
}

type Rect struct{ W, H float64 }
type Circle struct{ R float64 }

func (r Rect) Area() float64        { return r.W * r.H }
func (r Rect) Perimeter() float64   { return 2 * (r.W + r.H) }
func (c Circle) Area() float64      { return math.Pi * c.R * c.R }
func (c Circle) Perimeter() float64 { return 2 * math.Pi * c.R }

// Works with ANY Shape, now or in the future.
func describe(s Shape) string {
	return fmt.Sprintf("%T area=%.2f perimeter=%.2f", s, s.Area(), s.Perimeter())
}

func totalArea(shapes []Shape) float64 {
	sum := 0.0
	for _, s := range shapes {
		sum += s.Area()
	}
	return sum
}

// Small interfaces are the Go ideal: io.Reader has ONE method.
// fmt.Stringer is also one method — implement it to control how your type prints.
type Temperature float64

func (t Temperature) String() string { return fmt.Sprintf("%.1f°C", float64(t)) }

// Compile-time proof that Rect satisfies Shape (costs nothing at run time):
var _ Shape = Rect{}

func main() {
	shapes := []Shape{Rect{3, 4}, Circle{1}, Rect{1, 1}}
	for _, s := range shapes {
		fmt.Println(describe(s))
	}
	fmt.Printf("total area %.2f\n", totalArea(shapes))

	// ---------- type assertion and type switch ----------
	var s Shape = Circle{2}
	if c, ok := s.(Circle); ok { // comma-ok form never panics
		fmt.Println("it is a circle with radius", c.R)
	}
	// _ = s.(Rect)              // without ok, a wrong guess PANICS

	for _, sh := range shapes {
		switch v := sh.(type) { // v has the concrete type inside each case
			case Rect:
				fmt.Println("rect", v.W, "x", v.H)
			case Circle:
				fmt.Println("circle r =", v.R)
		}
	}

	// ---------- the empty interface: any ----------
	// `any` (= interface{}) accepts every value: fmt.Println takes ...any.
	// Powerful but you lose type safety; prefer real interfaces or generics (lesson 12).
	things := []any{42, "hi", 3.14, []int{1}, nil, Rect{1, 2}}
	for _, t := range things {
		fmt.Printf("%v (%T)\n", t, t)
	}

	// ---------- Stringer ----------
	fmt.Println(Temperature(21.5)) // Println notices String() and calls it

	// ---------- the standard library is full of tiny interfaces ----------
	// sort.Interface: Len, Less, Swap — sort anything.
	words := byLength{"banana", "kiwi", "apple", "fig"}
	sort.Sort(words)
	fmt.Println(words)

	// strings.NewReader returns something that is an io.Reader; many functions accept io.Reader.
	r := strings.NewReader("hello")
	buf := make([]byte, 3)
	n, _ := r.Read(buf)
	fmt.Println(n, string(buf[:n]))

	// ---------- THE classic gotcha: a nil pointer inside a non-nil interface ----------
	var p *Rect = nil
	var sh Shape = p
	fmt.Println("p == nil:", p == nil, "  sh == nil:", sh == nil) // true, false!
	// The interface holds (type=*Rect, value=nil), which is not the nil interface.
	// Rule: functions that return an interface should return a literal `nil` on
	// failure, never a typed nil pointer.
}

type byLength []string

func (b byLength) Len() int           { return len(b) }
func (b byLength) Less(i, j int) bool { return len(b[i]) < len(b[j]) }
func (b byLength) Swap(i, j int)      { b[i], b[j] = b[j], b[i] }

// TRY THIS
//   1. Add a Triangle type with Area and Perimeter and add it to `shapes` — nothing else changes.
//   2. Remove Perimeter from Circle and read the compile error.
//   3. Implement `String() string` on Rect so fmt prints "3x4 rect".
//
// NEXT: lesson 11 — errors.
