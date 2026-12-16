package textutil

import (
	"errors"
	"fmt"
	"os"
	"path/filepath"
	"strings"
	"testing"
	"unicode/utf8"
)

// ---------- 1. The simplest test ----------
func TestAverage(t *testing.T) {
	got, err := Average([]float64{1, 2, 3, 4})
	if err != nil {
		t.Fatalf("unexpected error: %v", err) // Fatalf stops this test right here
	}
	if got != 2.5 {
		t.Errorf("Average() = %v, want 2.5", got) // Errorf records the failure and continues
	}
}

// ---------- 2. Table-driven tests + subtests: THE Go idiom ----------
// One slice of cases, one loop. Adding a case is one line; each case gets a name
// so a failure says exactly which one broke.
func TestSlugify(t *testing.T) {
	tests := []struct {
		name  string
		input string
		want  string
	}{
		{"simple", "Hello World", "hello-world"},
		{"punctuation", "Hello, World!", "hello-world"},
		{"extra spaces", "  many   spaces  ", "many-spaces"},
		{"digits", "Go 1.24 released", "go-1-24-released"},
		{"unicode", "Crème Brûlée", "crème-brûlée"},
		{"empty", "", ""},
		{"only symbols", "!!!", ""},
	}
	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) { // each case is a subtest: go test -run TestSlugify/unicode
			t.Parallel() // subtests may run concurrently (safe: they share no state)
			if got := Slugify(tc.input); got != tc.want {
				t.Errorf("Slugify(%q) = %q, want %q", tc.input, got, tc.want)
			}
		})
	}
}

// ---------- 3. Testing errors ----------
func TestAverageEmpty(t *testing.T) {
	_, err := Average(nil)
	if !errors.Is(err, ErrEmpty) {
		t.Errorf("err = %v, want ErrEmpty", err)
	}
}

// ---------- 4. Helpers: t.Helper() makes failures point at the CALLER's line ----------
func assertEqual[T comparable](t *testing.T, got, want T) {
	t.Helper()
	if got != want {
		t.Errorf("got %v, want %v", got, want)
	}
}

func TestReverseWords(t *testing.T) {
	assertEqual(t, ReverseWords("one two  three"), "three two one")
	assertEqual(t, ReverseWords(""), "")
}

// ---------- 5. Temp files and cleanup are built in ----------
func TestWithTempFile(t *testing.T) {
	dir := t.TempDir() // deleted automatically when the test ends
	path := filepath.Join(dir, "note.txt")
	if err := os.WriteFile(path, []byte("hello"), 0o644); err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { /* runs at the end, even on failure: close connections, reset globals */ })
	data, _ := os.ReadFile(path)
	assertEqual(t, string(data), "hello")
}

// ---------- 6. Skipping slow or environment-specific tests ----------
func TestSlowThing(t *testing.T) {
	if testing.Short() {
		t.Skip("skipping in -short mode") // go test -short
	}
	assertEqual(t, 1+1, 2)
}

// ---------- 7. Benchmarks: go test -bench=. -benchmem ----------
func BenchmarkSlugify(b *testing.B) {
	for b.Loop() { // Go 1.24: b.Loop() replaces the old `for i := 0; i < b.N; i++`
		Slugify("The Quick Brown Fox Jumps Over The Lazy Dog")
	}
}

// ---------- 8. Fuzzing: the computer invents inputs to break your code ----------
// Seed values run on every normal `go test`; `go test -fuzz=...` explores new ones.
func FuzzReverseWords(f *testing.F) {
	f.Add("a b c")
	f.Add("  ")
	f.Add("héllo wörld")
	f.Fuzz(func(t *testing.T, s string) {
		if !utf8.ValidString(s) {
			t.Skip() // we only promise to handle valid UTF-8
		}
		once := ReverseWords(s)
		twice := ReverseWords(once)
		// Property: reversing twice gives back the words (normalised whitespace).
		if want := strings.Join(strings.Fields(s), " "); twice != want {
			t.Errorf("ReverseWords twice: got %q, want %q", twice, want)
		}
	})
}

// ---------- 9. Examples: documentation that is also a test ----------
// The `// Output:` comment is CHECKED. These show up on pkg.go.dev too.
func ExampleSlugify() {
	fmt.Println(Slugify("Hello, Gophers!"))
	// Output: hello-gophers
}

// ---------- 10. TestMain: setup/teardown for the whole package (rarely needed) ----------
func TestMain(m *testing.M) {
	// setup here (start a test database, ...)
	code := m.Run()
	// teardown here
	os.Exit(code)
}
