package exercises

import (
	"errors"
	"math"
	"reflect"
	"strconv"
	"sync"
	"testing"
)

func near(a, b float64) bool { return math.Abs(a-b) < 1e-9 }

func TestEx01Greeting(t *testing.T) {
	cases := map[string]string{"Ann": "Hello, Ann!", "": "Hello, stranger!", "世界": "Hello, 世界!"}
	for in, want := range cases {
		if got := Greeting(in); got != want {
			t.Errorf("Greeting(%q) = %q, want %q", in, got, want)
		}
	}
}

func TestEx02CelsiusToFahrenheit(t *testing.T) {
	cases := []struct{ c, f float64 }{{0, 32}, {100, 212}, {-40, -40}, {37, 98.6}}
	for _, tc := range cases {
		if got := CelsiusToFahrenheit(tc.c); !near(got, tc.f) {
			t.Errorf("CelsiusToFahrenheit(%v) = %v, want %v", tc.c, got, tc.f)
		}
	}
}

func TestEx03FizzBuzz(t *testing.T) {
	want := []string{"1", "2", "Fizz", "4", "Buzz", "Fizz", "7", "8", "Fizz", "Buzz", "11", "Fizz", "13", "14", "FizzBuzz"}
	if got := FizzBuzz(15); !reflect.DeepEqual(got, want) {
		t.Errorf("FizzBuzz(15) = %v, want %v", got, want)
	}
	if got := FizzBuzz(0); len(got) != 0 {
		t.Errorf("FizzBuzz(0) = %v, want empty", got)
	}
	if got := FizzBuzz(-3); len(got) != 0 {
		t.Errorf("FizzBuzz(-3) = %v, want empty", got)
	}
}

func TestEx04SumOfEvenSquares(t *testing.T) {
	if got := SumOfEvenSquares(); got != 0 {
		t.Errorf("no arguments: got %d, want 0", got)
	}
	if got := SumOfEvenSquares(1, 2, 3, 4); got != 20 {
		t.Errorf("got %d, want 20", got)
	}
	if got := SumOfEvenSquares(-2, 5, 7); got != 4 {
		t.Errorf("got %d, want 4", got)
	}
	nums := []int{2, 2, 2}
	if got := SumOfEvenSquares(nums...); got != 12 {
		t.Errorf("got %d, want 12", got)
	}
}

func TestEx05MinMax(t *testing.T) {
	lo, hi, err := MinMax([]int{4, -9, 7, 0})
	if err != nil || lo != -9 || hi != 7 {
		t.Errorf("MinMax = %d, %d, %v; want -9, 7, nil", lo, hi, err)
	}
	lo, hi, err = MinMax([]int{5})
	if err != nil || lo != 5 || hi != 5 {
		t.Errorf("single element: %d, %d, %v", lo, hi, err)
	}
	for _, empty := range [][]int{nil, {}} {
		lo, hi, err = MinMax(empty)
		if !errors.Is(err, ErrEmpty) || lo != 0 || hi != 0 {
			t.Errorf("empty: %d, %d, %v; want 0, 0, ErrEmpty", lo, hi, err)
		}
	}
}

func TestEx06WordFreq(t *testing.T) {
	got := WordFreq("Go, go! Rust. GO? c++ is 1 of 1.")
	want := map[string]int{"go": 3, "rust": 1, "c": 1, "is": 1, "1": 2, "of": 1}
	if !reflect.DeepEqual(got, want) {
		t.Errorf("WordFreq = %v, want %v", got, want)
	}
	if got := WordFreq("   ...  "); len(got) != 0 {
		t.Errorf("only punctuation: got %v, want empty", got)
	}
	if got := WordFreq("Ünï Ünï"); got["ünï"] != 2 {
		t.Errorf("unicode: got %v", got)
	}
}

func TestEx07Reverse(t *testing.T) {
	cases := map[string]string{"": "", "a": "a", "abc": "cba", "héllo": "olléh", "世界": "界世", "ab 😀": "😀 ba"}
	for in, want := range cases {
		if got := Reverse(in); got != want {
			t.Errorf("Reverse(%q) = %q, want %q", in, got, want)
		}
	}
}

func TestEx08Stack(t *testing.T) {
	var s Stack[string] // the zero value must work
	if s.Len() != 0 {
		t.Fatalf("new stack Len = %d", s.Len())
	}
	if v, ok := s.Pop(); ok || v != "" {
		t.Errorf("Pop on empty = %q, %v", v, ok)
	}
	if _, ok := s.Peek(); ok {
		t.Error("Peek on empty should report false")
	}
	s.Push("a")
	s.Push("b")
	s.Push("c")
	if v, ok := s.Peek(); !ok || v != "c" || s.Len() != 3 {
		t.Errorf("Peek = %q, %v, len %d", v, ok, s.Len())
	}
	for _, want := range []string{"c", "b", "a"} {
		if v, ok := s.Pop(); !ok || v != want {
			t.Errorf("Pop = %q, %v; want %q", v, ok, want)
		}
	}
	var ints Stack[int] // works for other types too
	ints.Push(7)
	if v, _ := ints.Pop(); v != 7 {
		t.Errorf("int stack: got %d", v)
	}
}

func TestEx09Shapes(t *testing.T) {
	var shapes = []Shape{Rect{3, 4}, Circle{1}, Rect{1, 1}}
	if got := (Rect{3, 4}).Area(); !near(got, 12) {
		t.Errorf("Rect.Area = %v", got)
	}
	if got := (Rect{3, 4}).Perimeter(); !near(got, 14) {
		t.Errorf("Rect.Perimeter = %v", got)
	}
	if got := (Circle{2}).Area(); !near(got, math.Pi*4) {
		t.Errorf("Circle.Area = %v", got)
	}
	if got := (Circle{2}).Perimeter(); !near(got, 4*math.Pi) {
		t.Errorf("Circle.Perimeter = %v", got)
	}
	if got, want := TotalArea(shapes), 12+math.Pi+1; !near(got, want) {
		t.Errorf("TotalArea = %v, want %v", got, want)
	}
	if got := TotalArea(nil); got != 0 {
		t.Errorf("TotalArea(nil) = %v", got)
	}
}

func TestEx10ParsePositive(t *testing.T) {
	if n, err := ParsePositive("42"); err != nil || n != 42 {
		t.Errorf("42: %d, %v", n, err)
	}
	for _, in := range []string{"0", "-5"} {
		n, err := ParsePositive(in)
		if n != 0 || !errors.Is(err, ErrNotPositive) {
			t.Errorf("%q: %d, %v; want 0 and ErrNotPositive", in, n, err)
		}
	}
	n, err := ParsePositive("abc")
	var numErr *strconv.NumError
	if n != 0 || err == nil || !errors.As(err, &numErr) {
		t.Errorf("abc: %d, %v; want 0 and an error wrapping *strconv.NumError", n, err)
	}
	if errors.Is(err, ErrNotPositive) {
		t.Error("a non-number must not be reported as ErrNotPositive")
	}
}

func TestEx11MapFilter(t *testing.T) {
	got := Map([]int{1, 2, 3}, func(n int) string { return strconv.Itoa(n * n) })
	if !reflect.DeepEqual(got, []string{"1", "4", "9"}) {
		t.Errorf("Map = %v", got)
	}
	if got := Map([]int(nil), func(n int) int { return n }); len(got) != 0 {
		t.Errorf("Map(nil) = %v", got)
	}
	even := Filter([]int{1, 2, 3, 4, 5, 6}, func(n int) bool { return n%2 == 0 })
	if !reflect.DeepEqual(even, []int{2, 4, 6}) {
		t.Errorf("Filter = %v", even)
	}
	if got := Filter([]string{"a"}, func(string) bool { return false }); len(got) != 0 {
		t.Errorf("Filter none = %v", got)
	}
}

func TestEx12Dedupe(t *testing.T) {
	if got := Dedupe([]int{3, 1, 3, 2, 1}); !reflect.DeepEqual(got, []int{3, 1, 2}) {
		t.Errorf("Dedupe ints = %v", got)
	}
	if got := Dedupe([]string{"b", "a", "b"}); !reflect.DeepEqual(got, []string{"b", "a"}) {
		t.Errorf("Dedupe strings = %v", got)
	}
	if got := Dedupe([]int(nil)); len(got) != 0 {
		t.Errorf("Dedupe(nil) = %v", got)
	}
	in := []int{1, 1, 2}
	Dedupe(in)
	if !reflect.DeepEqual(in, []int{1, 1, 2}) {
		t.Errorf("Dedupe must not modify its input, input is now %v", in)
	}
}

func TestEx13ParallelSum(t *testing.T) {
	nums := make([]int, 10_001)
	want := 0
	for i := range nums {
		nums[i] = i - 3000
		want += nums[i]
	}
	for _, workers := range []int{-2, 0, 1, 3, 8, 20_000} {
		if got := ParallelSum(nums, workers); got != want {
			t.Errorf("workers=%d: got %d, want %d", workers, got, want)
		}
	}
	if got := ParallelSum(nil, 4); got != 0 {
		t.Errorf("empty input: got %d", got)
	}
}

func TestEx14Fibonacci(t *testing.T) {
	var got []int
	for v := range Fibonacci(10) { // the channel must be closed, or this loop never ends
		got = append(got, v)
	}
	if want := []int{0, 1, 1, 2, 3, 5, 8, 13, 21, 34}; !reflect.DeepEqual(got, want) {
		t.Errorf("Fibonacci(10) = %v, want %v", got, want)
	}
	if v, ok := <-Fibonacci(0); ok {
		t.Errorf("Fibonacci(0) should be closed and empty, got %d", v)
	}
	if got := len(collect(Fibonacci(1))); got != 1 {
		t.Errorf("Fibonacci(1) yielded %d values", got)
	}
}

func collect(ch <-chan int) (out []int) {
	for v := range ch {
		out = append(out, v)
	}
	return
}

func TestEx15SafeCounter(t *testing.T) {
	c := NewSafeCounter()
	if c.Value("x") != 0 {
		t.Fatal("unknown key should be 0")
	}
	var wg sync.WaitGroup
	for range 100 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for range 100 {
				c.Inc("hits")
				c.Inc("other")
			}
		}()
	}
	wg.Wait()
	if c.Value("hits") != 10_000 || c.Value("other") != 10_000 {
		t.Errorf("hits=%d other=%d, want 10000 each (run with -race to find the bug)", c.Value("hits"), c.Value("other"))
	}
}
