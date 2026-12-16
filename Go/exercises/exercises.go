// Package exercises contains 15 practice exercises. Every function body is a
// stub that returns an empty/zero value and is marked "TODO". Replace each stub
// with a working implementation until all tests pass:
//
//	go test ./exercises                 # run everything (starts RED: every test fails)
//	go test ./exercises -run Ex05       # run ONE exercise
//	go test ./exercises -run Ex05 -v    # verbose
//	go test -race ./exercises           # also check for data races (exercises 13 and 15)
//
// Right now `go test ./exercises` compiles but every test FAILS. That is
// expected: the stubs return empty values until you write the code. Work through them in
// order. Each exercise names the lesson it practises; read the lesson first,
// then the hint, then write the code. Stuck? Peek at solutions/solutions.go —
// but try for at least ten minutes first. The tests (exercises_test.go) are
// the specification: read them to see exactly what is expected.
//
// The test file is identical to the one in ../solutions, so a green
// `go test ./exercises` means you are done.
package exercises

import "errors"

// ---------------------------------------------------------------------------
// Exercise 01 — strings and fmt              (lessons 01, 08)
// ---------------------------------------------------------------------------

// Greeting returns "Hello, <name>!". For an empty name it returns "Hello, stranger!".
//
// Hint: fmt.Sprintf builds a string; compare with "" (or use len(name) == 0).
func Greeting(name string) string {
	return "" // TODO: replace this stub
}

// ---------------------------------------------------------------------------
// Exercise 02 — numbers and conversions      (lesson 02)
// ---------------------------------------------------------------------------

// CelsiusToFahrenheit converts degrees Celsius to Fahrenheit: f = c * 9/5 + 32.
//
// Hint: with float64 values, 9.0/5.0 is 1.8. (With ints, 9/5 would be 1!)
func CelsiusToFahrenheit(c float64) float64 {
	return 0 // TODO: replace this stub
}

// ---------------------------------------------------------------------------
// Exercise 03 — loops and switch             (lesson 03)
// ---------------------------------------------------------------------------

// FizzBuzz returns the numbers 1..n as strings, but "Fizz" for multiples of 3,
// "Buzz" for multiples of 5 and "FizzBuzz" for multiples of both.
// FizzBuzz(5) is ["1" "2" "Fizz" "4" "Buzz"]. For n <= 0 return an empty slice.
//
// Hint: strconv.Itoa converts an int to a string; check "both" first.
func FizzBuzz(n int) []string {
	return nil // TODO: replace this stub
}

// ---------------------------------------------------------------------------
// Exercise 04 — variadic functions           (lesson 04)
// ---------------------------------------------------------------------------

// SumOfEvenSquares returns the sum of the squares of the even numbers it receives.
// SumOfEvenSquares(1, 2, 3, 4) is 2*2 + 4*4 = 20. With no arguments it returns 0.
//
// Hint: nums is a []int inside the function; n%2 == 0 tests evenness.
func SumOfEvenSquares(nums ...int) int {
	return 0 // TODO: replace this stub
}

// ---------------------------------------------------------------------------
// Exercise 05 — multiple returns and errors  (lessons 04, 11)
// ---------------------------------------------------------------------------

// ErrEmpty is returned when there is no data to work with.
var ErrEmpty = errors.New("empty input")

// MinMax returns the smallest and largest value of xs.
// For an empty (or nil) slice it returns 0, 0 and ErrEmpty.
//
// Hint: start from xs[0] and loop over the rest; the built-in min and max helps.
func MinMax(xs []int) (lo, hi int, err error) {
	return 0, 0, nil // TODO: replace this stub
}

// ---------------------------------------------------------------------------
// Exercise 06 — maps                         (lesson 07)
// ---------------------------------------------------------------------------

// WordFreq counts how often each word occurs. Words are case-insensitive
// ("Go" and "go" are the same) and consist of letters and digits only:
// punctuation separates words. "Go, go! Rust." gives {"go": 2, "rust": 1}.
//
// Hint: strings.FieldsFunc splits on any rune you choose;
// unicode.IsLetter / unicode.IsDigit classify runes; strings.ToLower.
func WordFreq(text string) map[string]int {
	return nil // TODO: replace this stub
}

// ---------------------------------------------------------------------------
// Exercise 07 — runes                        (lesson 08)
// ---------------------------------------------------------------------------

// Reverse returns s with its characters (runes, not bytes) in reverse order.
// Reverse("héllo") is "olléh"; Reverse("世界") is "界世".
//
// Hint: convert to []rune, swap from both ends, convert back to string.
func Reverse(s string) string {
	return "" // TODO: replace this stub
}

// ---------------------------------------------------------------------------
// Exercise 08 — generic types                (lessons 09, 12)
// ---------------------------------------------------------------------------

// Stack is a last-in-first-out collection of any type.
// The zero value is an empty stack, ready to use.
type Stack[T any] struct {
	items []T
}

// Push adds x on top of the stack.
func (s *Stack[T]) Push(x T) {
	// TODO: replace this stub
}

// Pop removes and returns the top item. The bool is false (and the item is the
// zero value) when the stack is empty.
func (s *Stack[T]) Pop() (T, bool) {
	var zero T
	return zero, false // TODO: replace this stub
}

// Peek returns the top item without removing it; false when empty.
func (s *Stack[T]) Peek() (T, bool) {
	var zero T
	return zero, false // TODO: replace this stub
}

// Len returns the number of items.
func (s *Stack[T]) Len() int {
	return 0 // TODO: replace this stub
}

// ---------------------------------------------------------------------------
// Exercise 09 — interfaces                   (lesson 10)
// ---------------------------------------------------------------------------

// Shape is anything with an area and a perimeter.
type Shape interface {
	Area() float64
	Perimeter() float64
}

// Rect is a rectangle.
type Rect struct{ W, H float64 }

// Circle is a circle.
type Circle struct{ R float64 }

// Area returns W*H.
func (r Rect) Area() float64 { return 0 } // TODO: replace this stub

// Perimeter returns 2*(W+H).
func (r Rect) Perimeter() float64 { return 0 } // TODO: replace this stub

// Area returns pi*R*R. (math.Pi)
func (c Circle) Area() float64 { return 0 } // TODO: replace this stub

// Perimeter returns 2*pi*R.
func (c Circle) Perimeter() float64 { return 0 } // TODO: replace this stub

// TotalArea adds up the areas of all shapes. An empty slice gives 0.
func TotalArea(shapes []Shape) float64 {
	return 0 // TODO: replace this stub
}

// ---------------------------------------------------------------------------
// Exercise 10 — error wrapping               (lesson 11)
// ---------------------------------------------------------------------------

// ErrNotPositive is returned by ParsePositive for zero and negative numbers.
var ErrNotPositive = errors.New("not a positive number")

// ParsePositive converts s to an int and requires it to be > 0.
//   - "42"   -> 42, nil
//   - "0"    -> 0, an error for which errors.Is(err, ErrNotPositive) is true
//   - "-5"   -> same as "0"
//   - "abc"  -> 0, an error that WRAPS the strconv error: `var ne *strconv.NumError; errors.As(err, &ne)` works
//
// Hint: strconv.Atoi, and fmt.Errorf with the %w verb to wrap.
func ParsePositive(s string) (int, error) {
	return 0, nil // TODO: replace this stub
}

// ---------------------------------------------------------------------------
// Exercise 11 — generic functions            (lesson 12)
// ---------------------------------------------------------------------------

// Map returns a new slice with f applied to every element of xs.
// Map(nil, f) returns an empty (possibly nil) slice, not a panic.
func Map[T, U any](xs []T, f func(T) U) []U {
	return nil // TODO: replace this stub
}

// Filter returns the elements of xs for which keep returns true, in order.
func Filter[T any](xs []T, keep func(T) bool) []T {
	return nil // TODO: replace this stub
}

// ---------------------------------------------------------------------------
// Exercise 12 — generics with comparable     (lessons 07, 12)
// ---------------------------------------------------------------------------

// Dedupe returns xs without duplicates, keeping the FIRST occurrence of each
// value and the original order. Dedupe([]int{3,1,3,2,1}) is [3 1 2].
//
// Hint: a map[T]struct{} remembers what you have seen.
func Dedupe[T comparable](xs []T) []T {
	return nil // TODO: replace this stub
}

// ---------------------------------------------------------------------------
// Exercise 13 — goroutines and WaitGroup     (lessons 14, 16)
// ---------------------------------------------------------------------------

// ParallelSum adds up nums using `workers` goroutines, each summing its own
// chunk. The result must equal the plain sum. workers <= 0 means 1; more
// workers than numbers is fine. The race detector must stay quiet.
//
// Hint: give each goroutine its own slot in a results slice (no shared writes),
// wait with sync.WaitGroup, then add the partial sums.
func ParallelSum(nums []int, workers int) int {
	return 0 // TODO: replace this stub
}

// ---------------------------------------------------------------------------
// Exercise 14 — channels                     (lesson 15)
// ---------------------------------------------------------------------------

// Fibonacci returns a channel that yields the first n Fibonacci numbers
// (0, 1, 1, 2, 3, 5, ...) and is then CLOSED. Fibonacci(0) yields nothing and
// is closed. The numbers are produced by a goroutine inside the function.
//
// Hint: make(chan int), `go func() { defer close(ch); ... }()`, return ch.
func Fibonacci(n int) <-chan int {
	ch := make(chan int)
	close(ch) // this stub yields nothing; TODO: replace it
	return ch
}

// ---------------------------------------------------------------------------
// Exercise 15 — mutexes                      (lesson 16)
// ---------------------------------------------------------------------------

// SafeCounter counts named events and may be used by many goroutines at once.
type SafeCounter struct {
	// add your fields here (a mutex and a map)
}

// NewSafeCounter returns a ready-to-use counter.
func NewSafeCounter() *SafeCounter {
	return &SafeCounter{} // TODO: replace this stub
}

// Inc adds one to the count of key.
func (c *SafeCounter) Inc(key string) {
	// TODO: replace this stub
}

// Value returns the current count of key (0 if never incremented).
func (c *SafeCounter) Value(key string) int {
	return 0 // TODO: replace this stub
}
