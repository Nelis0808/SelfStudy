// ============================================================
// Lesson 06 — Arrays and slices
//
// RUN: go run ./lessons/06_arrays_slices
//
// An ARRAY has a fixed length that is part of its type ([3]int != [4]int) and is
// copied on assignment. You rarely use arrays directly.
// A SLICE is a small view (pointer + length + capacity) onto an array. Slices
// are what you use for "lists" — they are Go's Vec / ArrayList / Python list.
// ============================================================

package main

import (
	"fmt"
	"slices"
	"sort"
)

func main() {
	// ---------- arrays ----------
	var arr [3]int                     // [0 0 0]
	arr2 := [...]string{"a", "b", "c"} // [...] lets the compiler count
	arr[1] = 5
	copyOfArr := arr // arrays are VALUES: this copies all three ints
	copyOfArr[0] = 99
	fmt.Println(arr, copyOfArr, arr2, len(arr2))

	// ---------- slices ----------
	s := []int{10, 20, 30} // a slice literal (no length between the brackets)
	s = append(s, 40, 50)  // append returns the (possibly new) slice: ALWAYS assign it back
	fmt.Println(s, "len", len(s), "cap", cap(s))

	fmt.Println(s[1:3], s[:2], s[3:]) // s[low:high] — high is exclusive; shares memory!

	// make(type, length, capacity)
	m := make([]int, 3)      // [0 0 0]
	m2 := make([]int, 0, 10) // empty but with room for 10 (no re-allocation while appending)
	fmt.Println(m, len(m2), cap(m2))

	// nil slice vs empty slice: both have len 0, both work with append and range.
	var nilS []int
	emptyS := []int{}
	fmt.Println(nilS == nil, emptyS == nil, len(nilS), len(emptyS))
	nilS = append(nilS, 1) // fine!
	fmt.Println(nilS)

	// ---------- the gotcha: slices SHARE memory ----------
	base := []int{1, 2, 3, 4, 5}
	view := base[1:3] // [2 3], len 2, cap 4 (it can "see" up to the end of base)
	view[0] = 99      // changes base too!
	fmt.Println("base after write through view:", base)
	view = append(view, 100) // fits in the capacity -> OVERWRITES base[3]
	fmt.Println("base after append:", base, "view:", view)
	// To get an independent copy:
	indep := slices.Clone(base) // or: append([]int(nil), base...) or copy(dst, src)
	indep[0] = -1
	fmt.Println("original untouched:", base[0], "clone:", indep[0])

	// A full slice expression limits capacity so append must copy:
	safe := base[1:3:3] // [low:high:max]
	safe = append(safe, 7)
	fmt.Println("base not affected this time:", base)

	// ---------- how append grows ----------
	var g []int
	lastCap := -1
	for i := range 20 {
		g = append(g, i)
		if cap(g) != lastCap {
			fmt.Printf("len=%2d cap=%2d\n", len(g), cap(g))
			lastCap = cap(g)
		}
	}

	// ---------- removing and inserting (no built-in helpers before 1.21) ----------
	r := []int{0, 1, 2, 3, 4}
	r = slices.Delete(r, 1, 3)  // remove indexes 1 and 2 -> [0 3 4]
	r = slices.Insert(r, 1, 42) // -> [0 42 3 4]
	fmt.Println(r)

	// ---------- the slices package (Go 1.21+) ----------
	nums := []int{5, 2, 8, 1}
	slices.Sort(nums)
	idx, found := slices.BinarySearch(nums, 5)
	fmt.Println(nums, slices.Contains(nums, 8), slices.Index(nums, 2), slices.Max(nums), idx, found)
	slices.Reverse(nums)
	fmt.Println(nums, slices.Equal(nums, []int{8, 5, 2, 1}))

	// Sorting structs with a custom comparison:
	type person struct {
		name string
		age  int
	}
	people := []person{{"Ann", 31}, {"Bob", 25}, {"Cy", 40}}
	slices.SortFunc(people, func(a, b person) int { return a.age - b.age })
	fmt.Println(people)
	sort.Slice(people, func(i, j int) bool { return people[i].name > people[j].name }) // the older API
	fmt.Println(people)

	// 2D slice
	grid := make([][]int, 3)
	for i := range grid {
		grid[i] = make([]int, 3)
		grid[i][i] = 1
	}
	fmt.Println(grid)
}

// TRY THIS
//   1. Predict what `base` looks like after `view = append(view, 100)`, then run.
//   2. Out-of-range read: fmt.Println(s[10]) -> panic: index out of range.
//   3. Reverse a slice by hand with two indexes (i, j := 0, len-1), then compare to slices.Reverse.
//
// NEXT: lesson 07 — maps.
