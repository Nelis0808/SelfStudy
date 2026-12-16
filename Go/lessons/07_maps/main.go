// ============================================================
// Lesson 07 — Maps
//
// RUN: go run ./lessons/07_maps
//
// A map is a hash table: key -> value. Keys must be comparable (ints, strings,
// bools, arrays, structs of those). Slices, maps and funcs cannot be keys.
// ============================================================

package main

import (
	"fmt"
	"maps"
	"slices"
	"sort"
	"strings"
)

func main() {
	// ---------- create ----------
	ages := map[string]int{"Ann": 31, "Bob": 25}
	scores := make(map[string]int) // empty, ready to use
	scores["x"] = 1

	// ---------- read, write, delete ----------
	ages["Cy"] = 40
	fmt.Println(ages["Ann"], len(ages))
	delete(ages, "Bob") // deleting a missing key is fine (no-op)

	// Reading a MISSING key gives the zero value — not an error:
	fmt.Println("Zed:", ages["Zed"]) // 0 ... but is Zed 0 years old, or absent?

	// The "comma ok" idiom tells the difference:
	if age, ok := ages["Zed"]; !ok {
		fmt.Println("Zed is not in the map (age would be", age, ")")
	}

	// ---------- the nil map trap ----------
	var nilMap map[string]int
	fmt.Println(nilMap["a"], len(nilMap)) // reading a nil map is fine
	// nilMap["a"] = 1                    // WRITING panics: assignment to entry in nil map

	// ---------- iteration order is RANDOM on purpose ----------
	// Never rely on it. Sort the keys when you need a stable order.
	for _, name := range slices.Sorted(maps.Keys(ages)) { // Go 1.23+
		fmt.Println(name, ages[name])
	}
	// (the pre-1.23 way:)
	keys := make([]string, 0, len(ages))
	for k := range ages {
		keys = append(keys, k)
	}
	sort.Strings(keys)
	fmt.Println(keys)

	// ---------- classic uses ----------
	// 1. counting
	words := strings.Fields("the cat and the hat and the bat")
	count := map[string]int{}
	for _, w := range words {
		count[w]++ // missing key starts at 0, so ++ just works
	}
	fmt.Println(count)

	// 2. a set: map with empty-struct values (uses zero memory per value)
	seen := map[string]struct{}{}
	for _, w := range words {
		seen[w] = struct{}{}
	}
	fmt.Println("distinct words:", len(seen))

	// 3. grouping: map of slices
	byLen := map[int][]string{}
	for w := range seen {
		byLen[len(w)] = append(byLen[len(w)], w) // append on a nil slice works
	}
	for _, l := range slices.Sorted(maps.Keys(byLen)) {
		slices.Sort(byLen[l])
		fmt.Println(l, byLen[l])
	}

	// ---------- maps are references ----------
	// Assigning or passing a map shares it; changes are visible everywhere.
	alias := ages
	alias["Dee"] = 22
	fmt.Println(ages["Dee"])
	clone := maps.Clone(ages) // independent copy
	clone["Eve"] = 1
	fmt.Println(len(ages), len(clone))

	// ---------- maps are NOT safe for concurrent use ----------
	// Two goroutines writing at once = crash ("concurrent map writes").
	// Protect with a sync.Mutex (lesson 16) or use sync.Map for special cases.

	// Struct keys work:
	type pos struct{ x, y int }
	grid := map[pos]string{{0, 0}: "origin", {1, 2}: "treasure"}
	fmt.Println(grid[pos{1, 2}])
}

// TRY THIS
//   1. Run the program several times — does the unsorted loop order change?
//      (Add `for k := range count { fmt.Print(k, " ") }` and try.)
//   2. Uncomment the nil-map write and read the panic.
//   3. Write wordFreq(text) that lowercases and counts words (exercise 06).
//
// NEXT: lesson 08 — strings, bytes and runes.
