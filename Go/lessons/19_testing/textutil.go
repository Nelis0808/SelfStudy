// Package textutil is a tiny library whose only purpose is to be tested in lesson 19.
package textutil

import (
	"errors"
	"strings"
	"unicode"
)

// Slugify turns a title into a URL-friendly slug: "Hello, World!" -> "hello-world".
func Slugify(s string) string {
	var b strings.Builder
	lastDash := true // avoids a leading dash
	for _, r := range strings.ToLower(s) {
		switch {
		case unicode.IsLetter(r) || unicode.IsDigit(r):
			b.WriteRune(r)
			lastDash = false
		case !lastDash:
			b.WriteByte('-')
			lastDash = true
		}
	}
	return strings.TrimSuffix(b.String(), "-")
}

// ReverseWords reverses the order of the words: "a b c" -> "c b a".
func ReverseWords(s string) string {
	words := strings.Fields(s)
	for i, j := 0, len(words)-1; i < j; i, j = i+1, j-1 {
		words[i], words[j] = words[j], words[i]
	}
	return strings.Join(words, " ")
}

// ErrEmpty is returned by Average when there is nothing to average.
var ErrEmpty = errors.New("textutil: empty input")

// Average returns the mean of the numbers.
func Average(xs []float64) (float64, error) {
	if len(xs) == 0 {
		return 0, ErrEmpty
	}
	sum := 0.0
	for _, x := range xs {
		sum += x
	}
	return sum / float64(len(xs)), nil
}
