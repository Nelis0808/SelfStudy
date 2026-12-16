// ============================================================
// Lesson 03 — Control flow: if, for, switch
//
// RUN: go run ./lessons/03_control_flow
//
// Go has FEW constructs: one loop keyword (`for`), if, switch, and goto (ignore it).
// No parentheses around conditions; braces are always required.
// ============================================================

package main

import "fmt"

func main() {
	// ---------- if ----------
	n := 7
	if n%2 == 0 {
		fmt.Println(n, "is even")
	} else if n > 5 {
		fmt.Println(n, "is odd and > 5")
	} else {
		fmt.Println(n, "is odd and small")
	}

	// `if` can run a short statement first; the variable lives only in the if/else chain.
	// You will see this pattern for errors all the time (lesson 11).
	if sq := n * n; sq > 40 {
		fmt.Println("square", sq, "is big")
	}

	// ---------- for: the only loop ----------
	for i := 0; i < 3; i++ { // classic C-style
		fmt.Print(i, " ")
	}
	fmt.Println()

	k := 0
	for k < 3 { // like `while`
		k++
	}
	fmt.Println("k =", k)

	for i := range 3 { // Go 1.22+: range over an integer -> 0, 1, 2
		fmt.Print(i, " ")
	}
	fmt.Println()

	count := 0
	for { // infinite loop; leave with break (or return)
		count++
		if count == 3 {
			break
		}
	}

	// continue skips to the next iteration
	for i := range 6 {
		if i%2 == 1 {
			continue
		}
		fmt.Print(i, " ")
	}
	fmt.Println()

	// range over a slice gives (index, value); over a string gives (byte index, rune).
	colours := []string{"red", "green", "blue"}
	for i, c := range colours {
		fmt.Printf("%d=%s ", i, c)
	}
	fmt.Println()
	for _, c := range colours { // _ ignores the index
		fmt.Print(len(c), " ")
	}
	fmt.Println()

	// Labels let break/continue leave an OUTER loop.
	outer:
	for i := range 3 {
		for j := range 3 {
			if i*j == 2 {
				fmt.Println("found i*j == 2 at", i, j)
				break outer
			}
		}
	}

	// ---------- switch ----------
	// No fall-through by default (no `break` needed), cases can be expressions,
	// and several values can share a case.
	day := 6
	switch day {
		case 1, 2, 3, 4, 5:
			fmt.Println("weekday")
		case 6, 7:
			fmt.Println("weekend")
		default:
			fmt.Println("not a day")
	}

	// A switch without a value is a cleaner if/else-if chain.
	temp := 23
	switch {
		case temp < 0:
			fmt.Println("freezing")
		case temp < 20:
			fmt.Println("cool")
		default:
			fmt.Println("warm")
	}

	// fallthrough is explicit and rare:
	switch 1 {
		case 1:
			fmt.Println("one")
			fallthrough
		case 2:
			fmt.Println("... and (because of fallthrough) two")
	}

	// ---------- defer: run something when the function returns ----------
	// Deferred calls run in LAST-IN-FIRST-OUT order. Used to close files, unlock mutexes.
	defer fmt.Println("deferred 1 (printed last)")
	defer fmt.Println("deferred 2 (printed second to last)")
	fmt.Println("end of main body")
}

// TRY THIS
//   1. FizzBuzz: print 1..30; multiples of 3 -> Fizz, of 5 -> Buzz, of both -> FizzBuzz.
//      (This is exercise 03 in exercises/, so peek only after you tried.)
//   2. Remove `break outer` from the labelled loop and see what changes.
//
// NEXT: lesson 04 — functions.
