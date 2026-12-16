// ============================================================
// Lesson 12 — Generics (type parameters, Go 1.18+)
//
// RUN: go run ./lessons/12_generics
//
// Generics let ONE function or type work for many types while staying
// type-checked. Before 1.18 you wrote the function per type or used `any`
// and lost safety. Use generics when the logic is the same for every type
// (containers, Map/Filter, min/max) — not as the default for everything.
// ============================================================

package main

import (
	"cmp"
	"errors"
	"fmt"
	"slices"
	"strings"
)

// ---------- a generic function ----------
// [T any] declares a type parameter. `any` = no restriction.
func First[T any](xs []T) (T, bool) {
	var zero T // the zero value of whatever T is
	if len(xs) == 0 {
		return zero, false
	}
	return xs[0], true
}

// A constraint limits which types are allowed. cmp.Ordered = anything with < and >.
func MaxOf[T cmp.Ordered](a, b T) T {
	if a > b {
		return a
	}
	return b
}

// You can define your own constraint as an interface with a type set.
type Number interface {
	~int | ~int64 | ~float64 // ~int also admits `type Celsius int`-style named types
}

func Sum[T Number](xs []T) T {
	var total T
	for _, x := range xs {
		total += x
	}
	return total
}

// Map, Filter, Reduce: two type parameters.
func Map[T, U any](xs []T, f func(T) U) []U {
	out := make([]U, 0, len(xs))
	for _, x := range xs {
		out = append(out, f(x))
	}
	return out
}

func Filter[T any](xs []T, keep func(T) bool) []T {
	var out []T
	for _, x := range xs {
		if keep(x) {
			out = append(out, x)
		}
	}
	return out
}

func Reduce[T, A any](xs []T, init A, f func(A, T) A) A {
	acc := init
	for _, x := range xs {
		acc = f(acc, x)
	}
	return acc
}

// `comparable` allows == and use as a map key.
func Contains[T comparable](xs []T, target T) bool {
	for _, x := range xs {
		if x == target {
			return true
		}
	}
	return false
}

// ---------- a generic type ----------
type Stack[T any] struct {
	items []T
}

func (s *Stack[T]) Push(x T) { s.items = append(s.items, x) }

func (s *Stack[T]) Pop() (T, error) {
	var zero T
	if len(s.items) == 0 {
		return zero, errors.New("stack is empty")
	}
	last := s.items[len(s.items)-1]
	s.items = s.items[:len(s.items)-1]
	return last, nil
}

func (s *Stack[T]) Len() int { return len(s.items) }

// A generic pair and a generic cache-like map wrapper:
type Pair[K comparable, V any] struct {
	Key K
	Val V
}

func SortedPairs[K cmp.Ordered, V any](m map[K]V) []Pair[K, V] {
	pairs := make([]Pair[K, V], 0, len(m))
	for k, v := range m {
		pairs = append(pairs, Pair[K, V]{k, v})
	}
	slices.SortFunc(pairs, func(a, b Pair[K, V]) int { return cmp.Compare(a.Key, b.Key) })
	return pairs
}

type Celsius float64

func main() {
	fmt.Println(First([]string{"a", "b"}))
	fmt.Println(First([]int{}))

	// The compiler infers T from the arguments. You can also write it: MaxOf[float64](1, 2.5)
	fmt.Println(MaxOf(3, 7), MaxOf("pear", "apple"), MaxOf(2.5, 1.5))
	fmt.Println(Sum([]int{1, 2, 3}), Sum([]float64{0.5, 0.25}), Sum([]Celsius{20, 1.5}))

	words := []string{"go", "rust", "python", "c"}
	lengths := Map(words, func(s string) int { return len(s) })
	long := Filter(words, func(s string) bool { return len(s) > 2 })
	joined := Reduce(words, "", func(acc string, s string) string { return acc + strings.ToUpper(s[:1]) })
	fmt.Println(lengths, long, joined)
	fmt.Println(Contains(words, "rust"), Contains([]int{1, 2}, 3))

	var st Stack[int]
	st.Push(1)
	st.Push(2)
	v, _ := st.Pop()
	_, err := (&Stack[string]{}).Pop()
	fmt.Println(v, st.Len(), err)

	fmt.Println(SortedPairs(map[string]int{"b": 2, "a": 1, "c": 3}))

	// The standard library now has generic helpers — prefer them over writing your own:
	//   slices: Sort, Contains, Index, Max, Min, Reverse, BinarySearch, Equal, ...
	//   maps:   Keys, Values, Clone, ...        cmp: Compare, Less, Or
	fmt.Println(slices.Max([]float64{1.5, 9.25, 3}), cmp.Compare("a", "b"), cmp.Or("", "default"))
}

// WHEN NOT TO USE GENERICS
//   * If an interface with a method does the job (lesson 10), use the interface.
//   * If you only have one concrete type today, write the concrete function.
//   * "Write a little duplicate code before you abstract" is good Go advice.
//
// TRY THIS
//   1. Write Keys[K comparable, V any](m map[K]V) []K.
//   2. Try Sum([]string{"a"}) and read the compile error about the constraint.
//   3. Implement a generic Queue[T] with Enqueue/Dequeue (see also exercise 08).
//
// NEXT: lesson 13 — iterators.
