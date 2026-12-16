// ============================================================
// Lesson 20 — Files, io.Reader/Writer and JSON
//
// RUN: go run ./lessons/20_io_files_json
//
// Two interfaces carry almost all I/O in Go:
//
//     type Reader interface { Read(p []byte) (n int, err error) }
//     type Writer interface { Write(p []byte) (n int, err error) }
//
// Files, network connections, HTTP bodies, buffers, gzip streams ... all are
// Readers and/or Writers, so the same helper works on every one of them.
// ============================================================

package main

import (
	"bufio"
	"encoding/json"
	"fmt"
	"io"
	"os"
	"path/filepath"
	"strings"
	"time"
)

type Task struct {
	ID       int       `json:"id"`
	Title    string    `json:"title"`
	Done     bool      `json:"done"`
	Tags     []string  `json:"tags,omitempty"` // omitted when empty
	Due      time.Time `json:"due,omitzero"`   // omitted when the zero time (Go 1.24)
	internal string    // lowercase = unexported = ignored by encoding/json
	Secret   string    `json:"-"` // never encoded
}

func main() {
	dir, err := os.MkdirTemp("", "gokit-lesson20-")
	if err != nil {
		panic(err)
	}
	defer os.RemoveAll(dir) // tidy up when done
	path := filepath.Join(dir, "notes.txt")

	// ---------- write and read a whole small file ----------
	if err := os.WriteFile(path, []byte("line one\nline two\nline three\n"), 0o644); err != nil {
		panic(err)
	}
	data, _ := os.ReadFile(path) // fine for small files: loads everything into memory
	fmt.Printf("%d bytes, %d lines\n", len(data), strings.Count(string(data), "\n"))

	// ---------- stream a big file line by line ----------
	f, err := os.Open(path)
	if err != nil {
		panic(err)
	}
	defer f.Close()
	sc := bufio.NewScanner(f)
	for n := 1; sc.Scan(); n++ {
		fmt.Printf("%d: %s\n", n, sc.Text())
	}
	if err := sc.Err(); err != nil {
		panic(err)
	}

	// ---------- append, buffered writing ----------
	af, _ := os.OpenFile(path, os.O_APPEND|os.O_WRONLY, 0o644)
	w := bufio.NewWriter(af) // batches small writes
	fmt.Fprintln(w, "line four")
	w.Flush() // do not forget: data sits in the buffer until Flush
	af.Close()

	// ---------- io.Reader is everywhere: same function, different sources ----------
	count := func(r io.Reader) int {
		n, _ := io.Copy(io.Discard, r)
		return int(n)
	}
	fmt.Println("from string:", count(strings.NewReader("abcdef")))
	f2, _ := os.Open(path)
	fmt.Println("from file:  ", count(f2))
	f2.Close()

	// Copy from one place to another, and combine readers/writers:
	var sb strings.Builder
	io.Copy(io.MultiWriter(&sb, io.Discard), io.LimitReader(strings.NewReader("hello world"), 5))
	fmt.Println("limited copy:", sb.String())

	// ---------- directories ----------
	os.Mkdir(filepath.Join(dir, "sub"), 0o755)
	os.WriteFile(filepath.Join(dir, "sub", "a.txt"), []byte("a"), 0o644)
	entries, _ := os.ReadDir(dir)
	for _, e := range entries {
		fmt.Println("entry:", e.Name(), "dir:", e.IsDir())
	}
	// filepath.Join builds paths with the right separator on Windows (\) and Linux (/).

	// ---------- JSON: marshal (Go -> JSON) ----------
	t := Task{ID: 1, Title: "Learn Go", Tags: []string{"study", "go"}, Secret: "x"}
	b, _ := json.Marshal(t)
	fmt.Println(string(b))
	pretty, _ := json.MarshalIndent(Task{ID: 2, Title: "Rest", Done: true}, "", "  ")
	fmt.Println(string(pretty))

	// ---------- JSON: unmarshal (JSON -> Go) ----------
	input := `{"id": 7, "title": "From JSON", "done": true, "unknown": 123}`
	var got Task
	if err := json.Unmarshal([]byte(input), &got); err != nil { // pass a POINTER
		panic(err)
	}
	fmt.Printf("%+v\n", got)

	// Errors are descriptive:
	err = json.Unmarshal([]byte(`{"id": "not a number"}`), &got)
	fmt.Println("error:", err)

	// Unknown JSON: decode into a map[string]any (numbers become float64).
	var anything map[string]any
	json.Unmarshal([]byte(`{"a": 1, "b": [true, null], "c": {"d": "x"}}`), &anything)
	fmt.Println(anything["a"], anything["b"], anything["c"])

	// ---------- stream JSON with Encoder/Decoder (files, HTTP bodies) ----------
	var out strings.Builder
	enc := json.NewEncoder(&out)
	for i := 1; i <= 2; i++ {
		enc.Encode(Task{ID: i, Title: fmt.Sprint("task ", i)}) // one JSON value per line
	}
	dec := json.NewDecoder(strings.NewReader(out.String()))
	dec.DisallowUnknownFields() // be strict when you control the format
	for dec.More() {
		var tk Task
		if err := dec.Decode(&tk); err != nil {
			break
		}
		fmt.Println("decoded:", tk.ID, tk.Title)
	}

	// ---------- stdin/stdout/stderr are files too ----------
	fmt.Fprintln(os.Stderr, "(this line went to stderr)")
}

// TRY THIS
//   1. Save a []Task to a JSON file and read it back (the project in this kit does this).
//   2. Change `omitempty` on Tags and see how the output changes.
//   3. Read a file that does not exist and print errors.Is(err, os.ErrNotExist).
//
// NEXT: lesson 21 — an HTTP server and client.
