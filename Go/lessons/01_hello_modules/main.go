// ============================================================
// Lesson 01 — Hello, Go: packages, modules and the go tool
//
// RUN: go run ./lessons/01_hello_modules        (from the Go/ folder)
//
// Go is a compiled, statically typed language made at Google. It was designed
// to be SMALL: few keywords (25), one standard formatter (gofmt), one build
// tool (go), fast compiles, and a standard library that covers a web server,
// JSON, testing and more. The result is code that all Go programmers format
// and structure the same way.
//
// Three words you need right away:
//
//   package  every file starts with one. `package main` = "this builds a program".
//   module   a folder tree with a go.mod file = one project (see ../../go.mod).
//   import   brings in another package, by path: "fmt", "strings", "gokit/solutions".
// ============================================================

package main // `main` + a func main() = an executable program

import (
	"fmt"     // formatted I/O: Println, Printf, Sprintf
	"os"      // operating-system things: args, env, exit codes
	"runtime" // information about the Go runtime
	"strings" // string helpers
)

// main is where execution starts — like `int main()` in C or `main()` in Java.
func main() {
	fmt.Println("Hello, Go!")

	// Printf uses "verbs": %s string, %d integer, %v any value, %T the TYPE, %q quoted.
	name := "Gopher"
	fmt.Printf("Hello, %s! (%d letters, type %T)\n", name, len(name), name)

	// Names that start with a CAPITAL letter are exported (visible to other
	// packages): fmt.Println, strings.ToUpper. Lowercase names are private to
	// their own package. There is no `public`/`private` keyword — the capital IS the rule.
	fmt.Println(strings.ToUpper("exported names start with a capital"))

	// The runtime knows which machine you are on.
	fmt.Println("Go version:", runtime.Version(), "on", runtime.GOOS+"/"+runtime.GOARCH)

	// Command-line arguments: os.Args[0] is the program itself.
	fmt.Println("number of arguments (incl. program name):", len(os.Args))

	// Exit codes: 0 = success, anything else = failure. Uncomment to try:
	// os.Exit(3)   // then run `echo $?` (Linux/macOS) or `echo $LASTEXITCODE` (PowerShell)
}

// ---------------------------------------------------------------------------
// The tools you will use every day (all built in):
//
//   go run ./lessons/01_hello_modules   compile to a temp file and run it
//   go build ./...                      compile everything, keep going if OK
//   go vet ./...                        find suspicious code (wrong Printf verbs, ...)
//   gofmt -l .                          list files that are not formatted
//   gofmt -w .                          format them (or `go fmt ./...`)
//   go test ./...                       run all tests
//
// TRY THIS
//   1. Change "Gopher" to your name and run again.
//   2. Add an import you don't use ("math") and run: Go REFUSES to compile.
//      Unused imports and unused variables are errors, not warnings.
//   3. Make the code ugly (remove indentation) and run `gofmt -w lessons/01_hello_modules/main.go`.
//
// NEXT: lesson 02 — variables, types and constants.
// ---------------------------------------------------------------------------
