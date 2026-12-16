// ============================================================
// Lesson 08 — Strings, bytes and runes (UTF-8)
//
// RUN: go run ./lessons/08_strings_runes
//
// A Go string is an immutable sequence of BYTES, conventionally UTF-8 text.
// That means len("é") is 2, not 1. Three words to keep apart:
//
//   byte   one 8-bit value (uint8)
//   rune   one Unicode code point (int32) — what a human calls "a character", mostly
//   string a read-only byte slice
// ============================================================

package main

import (
	"fmt"
	"strconv"
	"strings"
	"unicode"
	"unicode/utf8"
)

func main() {
	s := "héllo, 世界"
	fmt.Println("bytes:", len(s), " runes:", utf8.RuneCountInString(s))

	// Indexing gives a BYTE; range gives RUNES (with the byte offset where each starts).
	fmt.Println(s[0], s[1]) // 104 195 — 195 is the first half of "é"
	for i, r := range s {
		fmt.Printf("%d:%c ", i, r)
	}
	fmt.Println()

	// To work per character, convert to []rune (a copy) and back.
	rs := []rune(s)
	fmt.Println(len(rs), string(rs[1]), string(rs[len(rs)-1]))
	for i, j := 0, len(rs)-1; i < j; i, j = i+1, j-1 {
		rs[i], rs[j] = rs[j], rs[i]
	}
	fmt.Println("reversed:", string(rs)) // reversing bytes would corrupt "é" and the Chinese characters

	// Strings are immutable: s[0] = 'H' does not compile. Build a new one.
	s2 := "H" + s[1:]
	fmt.Println(s2)

	// ---------- the strings package ----------
	text := "  Go is fun, Go is fast  "
	fmt.Println(strings.TrimSpace(text))
	fmt.Println(strings.Contains(text, "fun"), strings.Count(text, "Go"), strings.Index(text, "fast"))
	fmt.Println(strings.ToUpper(text), strings.ToLower("ABC"))
	fmt.Println(strings.ReplaceAll(text, "Go", "Rust"))
	parts := strings.Split("a,b,c", ",")
	fmt.Println(parts, len(parts), strings.Join(parts, "-"))
	fmt.Printf("%q\n", strings.Fields(text)) // split on any whitespace, drops empties
	fmt.Println(strings.HasPrefix("golang", "go"), strings.HasSuffix("golang", "ng"))
	fmt.Println(strings.Repeat("ab", 3))
	before, after, found := strings.Cut("key=value", "=")
	fmt.Println(before, after, found)

	// ---------- building strings efficiently ----------
	// "a" + "b" in a loop copies every time (O(n^2)). Use strings.Builder.
	var sb strings.Builder
	for i := range 5 {
		fmt.Fprintf(&sb, "%d,", i) // Builder is an io.Writer
	}
	fmt.Println(sb.String(), sb.Len())

	// ---------- conversions with strconv ----------
	n, err := strconv.Atoi("123")
	fmt.Println(n+1, err)
	_, err = strconv.Atoi("12x")
	fmt.Println("error:", err)
	f, _ := strconv.ParseFloat("2.5", 64)
	b, _ := strconv.ParseBool("true")
	fmt.Println(f*2, b, strconv.Itoa(99)+"!", strconv.Quote("hi\n"))
	// string(65) is the CHARACTER 'A', not "65" — vet warns about this. Use strconv.Itoa for digits.

	// ---------- unicode helpers ----------
	for _, r := range "aZ9 é!" {
		fmt.Printf("%q letter=%v digit=%v space=%v upper=%v\n", r, unicode.IsLetter(r), unicode.IsDigit(r), unicode.IsSpace(r), unicode.IsUpper(r))
	}

	// ---------- formatting verbs worth knowing ----------
	fmt.Printf("%v|%+v|%#v|%T\n", struct{ A int }{1}, struct{ A int }{1}, struct{ A int }{1}, 3.5)
	fmt.Printf("[%5d] [%-5d] [%05d] [%x] [%b] [%8.3f] [%e]\n", 42, 42, 42, 255, 5, 3.14159, 12345.678)
	fmt.Printf("[%10s] [%-10s] [%q] [%U]\n", "right", "left", "quoted", '世')

	// Raw string literals use backticks: no escapes, can span lines (great for regex, JSON, SQL).
	raw := `C:\temp\new
second line`
	fmt.Println(raw)

	// Comparing strings: == works, and < > compare byte-wise (not by dictionary rules).
	fmt.Println("apple" < "banana", "Zebra" < "apple")
	fmt.Println(strings.EqualFold("Go", "GO")) // case-insensitive compare
}

// TRY THIS
//   1. What does len("世界") print? And utf8.RuneCountInString("世界")?
//   2. Write isPalindrome(s string) bool that ignores case and non-letters.
//   3. Implement reverse(s string) string that is safe for all of Unicode (exercise 07).
//
// NEXT: lesson 09 — structs and methods.
