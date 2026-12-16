// ============================================================
// Lesson 09 — Structs, methods and embedding
//
// RUN: go run ./lessons/09_structs_methods
//
// Go has no classes and no inheritance. It has:
//   struct      a bundle of named fields (data)
//   methods     functions attached to any type you define (behaviour)
//   embedding   put one struct inside another to REUSE its fields and methods
//   interfaces  (lesson 10) say what something can DO
// ============================================================

package main

import "fmt"

type Rect struct {
	W, H float64
}

// A method is a function with a receiver in front of its name.
// VALUE receiver: gets a copy. Good for small, read-only things.
func (r Rect) Area() float64 { return r.W * r.H }

// POINTER receiver: can change the original, and avoids copying big structs.
func (r *Rect) Scale(f float64) {
	r.W *= f
	r.H *= f
}

// Rule of thumb: if ANY method needs a pointer receiver, give ALL methods of
// that type pointer receivers, so the method set is consistent.

// A constructor is just a function by convention called NewXxx.
type Account struct {
	owner   string // lowercase = private to this package
	Balance float64
}

func NewAccount(owner string, opening float64) *Account {
	return &Account{owner: owner, Balance: opening}
}

func (a *Account) Owner() string { return a.owner } // getter (note: no "Get" prefix in Go)

func (a *Account) Deposit(amount float64) error {
	if amount <= 0 {
		return fmt.Errorf("deposit must be positive, got %.2f", amount)
	}
	a.Balance += amount
	return nil
}

// ---------- embedding ----------
type Animal struct {
	Name string
}

func (a Animal) Describe() string { return "I am " + a.Name }
func (a Animal) Sound() string    { return "..." }

type Dog struct {
	Animal // embedded: Dog gets Name, Describe and Sound "for free"
	Breed  string
}

// Dog can override: defining Sound on Dog hides Animal.Sound.
func (d Dog) Sound() string { return "Woof" }

func main() {
	// ---------- creating structs ----------
	r1 := Rect{W: 3, H: 4} // named fields (preferred: order-independent, readable)
	r2 := Rect{5, 6}       // positional (fragile if fields change)
	var r3 Rect            // zero value: {0 0}
	fmt.Println(r1, r2, r3)
	fmt.Printf("%v | %+v | %#v\n", r1, r1, r1) // different levels of detail

	// ---------- methods ----------
	fmt.Println("area:", r1.Area())
	r1.Scale(2) // Go takes &r1 for you because r1 is addressable
	fmt.Println("scaled:", r1, r1.Area())

	// ---------- constructor + private fields ----------
	acc := NewAccount("Ann", 100)
	if err := acc.Deposit(-5); err != nil {
		fmt.Println("error:", err)
	}
	_ = acc.Deposit(50)
	fmt.Println(acc.Owner(), acc.Balance)

	// ---------- embedding ----------
	d := Dog{Animal: Animal{Name: "Rex"}, Breed: "Lab"}
	fmt.Println(d.Name, "|", d.Describe(), "|", d.Sound(), "|", d.Animal.Sound())
	// Promoted fields and methods are reached directly (d.Name) — this is
	// COMPOSITION ("has a"), not inheritance ("is a"): a Dog is not an Animal for the type checker.

	// ---------- anonymous structs & comparison ----------
	pt := struct{ X, Y int }{1, 2}
	fmt.Println(pt, pt == struct{ X, Y int }{1, 2}) // structs of comparable fields can be compared with ==

	// ---------- struct tags (used by encoding/json, lesson 20) ----------
	type User struct {
		Name string `json:"name"`
		Age  int    `json:"age,omitempty"`
	}
	fmt.Printf("%+v\n", User{Name: "Ann"})

	// ---------- slices of structs: modify through the index, not the loop copy ----------
	rects := []Rect{{1, 1}, {2, 2}}
	for _, r := range rects {
		r.Scale(10) // changes the COPY r
	}
	fmt.Println("unchanged:", rects)
	for i := range rects {
		rects[i].Scale(10) // changes the element
	}
	fmt.Println("changed:", rects)
}

// TRY THIS
//   1. Change Scale to a VALUE receiver and see that r1 no longer changes.
//   2. Add a Withdraw method that refuses to go below zero (return an error).
//   3. Embed a `Logger` struct in Account and call its method from Deposit.
//
// NEXT: lesson 10 — interfaces.
