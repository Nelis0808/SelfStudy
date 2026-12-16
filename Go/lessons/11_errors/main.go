// ============================================================
// Lesson 11 — Errors are values
//
// RUN: go run ./lessons/11_errors
//
// Go has no exceptions for normal failures. A function that can fail returns an
// `error` as its LAST result, and the caller checks it right away:
//
//     value, err := doSomething()
//     if err != nil { ... }
//
// `error` is just an interface with one method: Error() string.
// It looks repetitive at first; the payoff is that every failure path is
// visible in the code and you can never "forget" an exception exists.
// ============================================================

package main

import (
	"errors"
	"fmt"
	"os"
	"strconv"
)

// ---------- sentinel errors: fixed values you compare against ----------
var ErrNotFound = errors.New("not found")
var ErrNegative = errors.New("negative amount")

// ---------- a custom error type: carries extra data ----------
type ValidationError struct {
	Field string
	Value any
}

func (e *ValidationError) Error() string {
	return fmt.Sprintf("invalid %s: %v", e.Field, e.Value)
}

var users = map[int]string{1: "Ann", 2: "Bob"}

func findUser(id int) (string, error) {
	name, ok := users[id]
	if !ok {
		// %w WRAPS an error: adds context but keeps the original inspectable.
		return "", fmt.Errorf("findUser(%d): %w", id, ErrNotFound)
	}
	return name, nil
}

func parseAge(s string) (int, error) {
	n, err := strconv.Atoi(s)
	if err != nil {
		return 0, fmt.Errorf("parseAge: %w", err) // wraps *strconv.NumError
	}
	if n < 0 || n > 150 {
		return 0, &ValidationError{Field: "age", Value: n}
	}
	return n, nil
}

func withdraw(balance, amount float64) (float64, error) {
	if amount < 0 {
		return balance, ErrNegative
	}
	return balance - amount, nil
}

// A function that cleans up: defer runs even when we return early on an error.
func readFirstLine(path string) (line string, err error) {
	f, err := os.Open(path)
	if err != nil {
		return "", fmt.Errorf("readFirstLine: %w", err)
	}
	defer f.Close() // always runs
	buf := make([]byte, 20)
	n, _ := f.Read(buf)
	return string(buf[:n]), nil
}

func main() {
	// ---------- the basic pattern ----------
	if _, err := findUser(3); err != nil {
		fmt.Println("error:", err) // findUser(3): not found
	}

	// ---------- errors.Is: "is this error (or anything it wraps) X?" ----------
	_, err := findUser(3)
	fmt.Println("errors.Is NotFound:", errors.Is(err, ErrNotFound))
	fmt.Println("err == ErrNotFound:", err == ErrNotFound) // false! it is wrapped; use errors.Is

	// ---------- errors.As: "is there an error of this TYPE in the chain?" ----------
	_, err = parseAge("200")
	var ve *ValidationError
	if errors.As(err, &ve) {
		fmt.Println("validation problem in field", ve.Field, "with value", ve.Value)
	}

	_, err = parseAge("abc")
	var numErr *strconv.NumError
	fmt.Println(err, "| is NumError:", errors.As(err, &numErr), "| unwrapped:", errors.Unwrap(err))

	// ---------- standard-library errors are inspectable too ----------
	_, err = readFirstLine("/definitely/not/here.txt")
	fmt.Println(err)
	fmt.Println("is os.ErrNotExist:", errors.Is(err, os.ErrNotExist))

	// ---------- combining several errors ----------
	joined := errors.Join(ErrNegative, ErrNotFound)
	fmt.Println(errors.Is(joined, ErrNotFound), "|", joined)

	_, err = withdraw(10, -5)
	fmt.Println(err)

	// ---------- the nil error check is not optional ----------
	// Ignoring an error with _ compiles, but `go vet` and linters shout, and the
	// bug will find you later. Handle it, return it (with context), or log it.

	// ---------- panic is NOT for ordinary errors ----------
	// Use it only when the program cannot continue (impossible state, bad
	// startup configuration). Libraries should return errors, not panic.
}

// GUIDELINES THE GO COMMUNITY FOLLOWS
//   * Return errors, don't hide them. Add context when passing them up: fmt.Errorf("doing X: %w", err).
//   * Error strings are lower-case and have no trailing punctuation ("not found", not "Not found.").
//   * Handle an error ONCE: either log it or return it, not both.
//   * Use errors.Is / errors.As instead of == or string matching.
//
// TRY THIS
//   1. Add an ErrEmptyName sentinel and a validateName(string) error function.
//   2. Print err with %v, %q and %#v to see how each looks.
//   3. Write parsePositive(s string) (int, error) (exercise 10).
//
// NEXT: lesson 12 — generics.
