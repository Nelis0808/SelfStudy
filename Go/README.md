# Learning Go

A starter kit for learning Go, built the same way as the other kits in this repo: a short "why this
language" primer, **runnable** lessons you can poke at immediately, a cheat sheet to keep open while
you work, practice exercises with tests, and one complete small project (a web service).

No prior Go needed. If you know Python, JavaScript, Java or C++ you already have most of the
background. The kit points out where Go is deliberately different. Go is one of the smallest
mainstream languages: you can learn all of it in a few weeks, and the lessons here follow the order
that makes it click.

Everything in the kit uses **only the standard library** (no third-party packages), so there is
nothing to download except Go itself.

---

## 1. Why learn Go / where it is used

Go is a **compiled, statically typed language with a garbage collector**, made at Google (2009) for
servers and tools. It compiles in seconds to a single, self-contained binary, and it has concurrency
built into the language.

| Domain | Examples |
|---|---|
| **Cloud and DevOps tooling** | Docker, Kubernetes, Terraform, Prometheus, Grafana agents, `gh` (GitHub CLI) |
| **Web services and APIs** | The standard `net/http` server is production-grade; many companies run their backends in Go |
| **Networking and proxies** | Caddy, Traefik, CockroachDB, etcd |
| **Command-line tools** | Fast startup, one binary per OS: `go build` for Windows, macOS and Linux from any machine |
| **Concurrent / data pipelines** | Thousands of goroutines are normal |

The pattern: **network services and tools where you want C-like deployment (one file) and
Python-like productivity**, with concurrency that is easy to get right. The trade-offs: a small
feature set on purpose (you write explicit loops and `if err != nil`), a garbage collector (not for
hard real-time or kernels), and no inheritance or exceptions.

---

## 2. How this kit is organised

```
Go/
├── README.md                    This file: the guide and cheat sheet
├── go.mod                       Module definition: ONE module for the whole kit
├── .gitignore
│
├── lessons/                     One runnable program per concept (22 lessons)
│   ├── 01_hello_modules/        main.go    ...    run: go run ./lessons/01_hello_modules
│   ├── 02_variables_types/      03_control_flow/       04_functions/        05_pointers/
│   ├── 06_arrays_slices/        07_maps/               08_strings_runes/    09_structs_methods/
│   ├── 10_interfaces/           11_errors/             12_generics/         13_iterators/
│   ├── 14_goroutines/           15_channels/           16_sync_race/        17_context/
│   ├── 18_concurrency_patterns/ 19_testing/ (a package with tests, not a program)
│   └── 20_io_files_json/        21_http/               22_cli_time_slog/
│
├── exercises/                   15 exercises: stubs + tests (start RED)
│   ├── exercises.go
│   └── exercises_test.go
├── solutions/                   The same 15 exercises, solved (all green)
│   ├── solutions.go
│   └── solutions_test.go
│
└── project-linkshort/           A URL-shortener web service: net/http + JSON + tests
    ├── README.md                What it does, how to run and test it, what it teaches
    ├── cmd/linkshort/main.go    The program
    └── internal/{store,server}/ The logic, with tests
```

**Suggested order:**

1. Install Go (§3) and read §4–5.
2. Work through `lessons/` in numeric order. Each file is short, heavily commented and starts with a
   `RUN:` line. Run it, read the code, then do the **TRY THIS** list at the bottom: change values,
   break things on purpose, run again.
3. After lessons 01–04, 06–12 and 14–16 do the matching exercises (each exercise names its lesson).
4. Read and run `project-linkshort/` — it uses everything from step 2 in one real program.
5. See §8 for where to go next.

---

## 3. Installing Go

This kit needs **Go 1.24 or newer** (it uses `for range 10`, iterators (1.23), `b.Loop()` and
`omitzero` (1.24)). It was built and tested with Go 1.24.7. Pick your system, each block is ready to paste.

**Linux (Debian/Ubuntu, x86-64)**: the official tarball (the `apt` package is often too old):

```bash
cd /tmp
curl -LO https://go.dev/dl/go1.24.7.linux-amd64.tar.gz
sudo rm -rf /usr/local/go && sudo tar -C /usr/local -xzf go1.24.7.linux-amd64.tar.gz
echo 'export PATH=$PATH:/usr/local/go/bin:$HOME/go/bin' >> ~/.bashrc
source ~/.bashrc
```

On an ARM server (such as an Oracle ARM VM) use `go1.24.7.linux-arm64.tar.gz` instead.

**macOS**: `brew install go` (or download the installer from <https://go.dev/dl/>).

**Windows (PowerShell)**:

```powershell
winget install --id GoLang.Go -e
# Then CLOSE and REOPEN PowerShell so the new PATH is picked up.
```

Verify (same on every system):

```bash
go version      # should say go1.24 or newer
go env GOPATH   # where downloaded modules are cached
```

> The installation commands were not run while this kit was written (the build machine had Go
> pre-installed). If a download link has changed, get the current one from <https://go.dev/dl/>.

If you have Go 1.21–1.23 installed, the `go 1.24` line in `go.mod` makes the `go` command download the
newer toolchain automatically the first time (`GOTOOLCHAIN=auto`), as long as you are online.

**Editor (optional but strongly recommended):** VS Code with the official
[Go extension](https://marketplace.visualstudio.com/items?itemName=golang.go) gives you completion,
inline errors, "run test" buttons and automatic formatting on save.

```bash
code --install-extension golang.go
```

No local install? The [Go Playground](https://go.dev/play/) runs single-file programs in the browser
(most single-file lessons work there; the ones that need files, the network or several packages, and the project, need a real install).

Get the kit and check it works:

```bash
git clone https://github.com/Nelis0808/SelfStudy.git
cd SelfStudy/Go
go run ./lessons/01_hello_modules
go test ./solutions
```

---

## 4. Anatomy of a Go program and the `go` tool

```go
package main                          // (1) every file belongs to a package; `main` builds a program

import "fmt"                          // (2) import by path

func main() {                         // (3) the entry point
    name := "Go"                      // (4) := declares and infers the type
    fmt.Printf("Hello, %s!\n", name)  // (5) Capitalised names are exported (public)
}
```

There is no semicolon, no `public`/`private` keyword and no header file. **`gofmt` formats all Go code
identically**, so there are no style arguments: your editor runs it on save.

All commands run from this `Go/` folder (where `go.mod` is). `./lessons/05_pointers` means "the
package in that folder".

| Task | Command |
|---|---|
| Run a lesson | `go run ./lessons/05_pointers` |
| Run a lesson with the race detector | `go run -race ./lessons/14_goroutines` |
| Build a binary (named after the folder) | `go build ./project-linkshort/cmd/linkshort` |
| Build into a chosen file | `go build -o linkshort ./project-linkshort/cmd/linkshort` |
| Compile everything (no output files) | `go build ./...` |
| Find suspicious code | `go vet ./...` |
| Format all code | `gofmt -w .`  (or `go fmt ./...`) |
| Run the tests of one package | `go test ./solutions` |
| Run one test by name (regex) | `go test ./exercises -run Ex05 -v` |
| Tests with data-race detection | `go test -race ./...` |
| Test coverage | `go test -cover ./solutions` |
| Benchmarks | `go test -bench=. -benchmem ./lessons/19_testing` |
| Read documentation in the terminal | `go doc strings.Split` or `go doc net/http.Server` |
| Start your own project | `mkdir myapp && cd myapp && go mod init myapp` |
| Add a third-party package | `go get github.com/some/package@latest` |
| Tidy `go.mod` after changing imports | `go mod tidy` |
| Cross-compile for Windows from Linux/macOS | `GOOS=windows GOARCH=amd64 go build ./project-linkshort/cmd/linkshort` |
| Cross-compile in PowerShell | `$env:GOOS="linux"; $env:GOARCH="amd64"; go build ./project-linkshort/cmd/linkshort` |

`go run` is `python file.py` and `gcc file.c && ./a.out` in one step; `go.mod` is `package.json` /
`requirements.txt`; `go.sum` is the lock/checksum file. **`go test ./...` runs `exercises/` too,
which fails on purpose until you solve the exercises**; use `go test ./solutions ./lessons/... ./project-linkshort/...`
for a green run.

---

## 5. Go vs Python / Java / C++ / Rust

| Idea | Python | Java | C++ | Rust | **Go** |
|---|---|---|---|---|---|
| Typing | dynamic | static | static | static | **static, with inference** (`x := 5`) |
| Memory | GC | GC | manual / RAII | ownership | **GC**, plus pointers (no arithmetic) |
| Null | `None` | `null` | `nullptr` | `Option<T>` | **`nil`** for pointers, slices, maps, interfaces; every type has a zero value |
| Errors | exceptions | exceptions | exceptions | `Result` + `?` | **`error` values**: `if err != nil` (no exceptions; `panic` only for bugs) |
| Classes / inheritance | classes | classes | classes | structs + traits | **structs + methods**, no inheritance; composition by **embedding** |
| Interfaces | duck typing | `implements` | abstract classes | `impl Trait` | **implicit**: having the methods is enough |
| Generics | n/a | yes (erased) | templates | yes | **yes since 1.18**, deliberately simple |
| Concurrency | GIL, asyncio | threads | threads | threads, async | **goroutines + channels** built in |
| Build / deps | pip | Maven/Gradle | CMake | cargo | **`go` tool**, one binary, no external build files |
| Tests | pytest | JUnit | gtest | built in | **built in** (`go test`) |
| Compile speed | n/a | medium | slow | slow | **very fast** |
| Output | interpreter needed | JVM needed | binary | binary | **one static binary** |
| Overloading / default args | defaults | overloading | both | neither | **neither**: different names, variadics, option structs |

### The genuinely new ideas (take these slowly)

1. **Errors as values** (lesson 11): every failure is returned and checked explicitly.
2. **Slices share memory** (lesson 06): a slice is a window on an array, so two slices can see the same data. Learn `append`'s behaviour.
3. **Interfaces are implicit** (lesson 10): "accept interfaces, return structs"; small interfaces (1–3 methods) are best.
4. **Value semantics and pointers** (lessons 05, 09): everything is passed by copy; pointers are for sharing and mutation.
5. **Goroutines and channels** (lessons 14–18): concurrency without callbacks or async/await colouring; `go f()` and communicate over channels.
6. **`context` everywhere** (lesson 17): the first parameter of anything that blocks.
7. **Zero values are useful** (lessons 02, 09): `var mu sync.Mutex` and `var sb strings.Builder` work without constructors.

Everything else (loops, functions, structs, maps) will feel familiar. Go is intentionally boring: that is its strength.

---

## 6. Core concepts cheat sheet

Each snippet has a matching lesson in `lessons/`.

### Variables, types, constants (02)
```go
x := 5                      // int, inferred, only inside functions
var count uint64            // zero value: 0
const Max = 100
const ( A = iota; B; C )    // 0 1 2   (enum-like)
f := float64(x) * 1.5       // no implicit conversions: convert explicitly
```

### Control flow (03)
```go
if v, err := f(); err != nil { return err } else { use(v) }
for i := 0; i < 3; i++ { }      for i := range 3 { }      for cond { }      for { break }
for i, v := range slice { }     for k, v := range m { }   for _, r := range "héllo" { } // runes
switch { case x < 0: ...; case x == 0: ...; default: ... }  // no fall-through
defer f.Close()                 // runs when the function returns (LIFO)
```

### Functions (04)
```go
func divide(a, b float64) (float64, error) { ... }       // multiple results
func sum(nums ...int) int { ... }                        // variadic: sum(1, 2), sum(xs...)
add := func(a, b int) int { return a + b }               // function value / closure
```

### Pointers (05) and structs (09)
```go
p := &x;  *p = 10                                        // address-of and dereference
type User struct { Name string; Age int }
u := User{Name: "Ann"};  pu := &u;  pu.Age = 31          // pu.Age means (*pu).Age
func (u User) Greeting() string { ... }                  // value receiver: works on a copy
func (u *User) Birthday() { u.Age++ }                    // pointer receiver: changes the original
type Admin struct { User; Level int }                    // embedding: Admin has Name, Greeting, ...
```

### Slices and maps (06, 07)
```go
s := []int{1, 2, 3};   s = append(s, 4);   s[1:3];   len(s);  cap(s)
t := slices.Clone(s);  slices.Sort(s);     slices.Contains(s, 3)
m := map[string]int{"a": 1};  m["b"]++;    v, ok := m["z"];   delete(m, "a")
keys := slices.Sorted(maps.Keys(m))                      // maps iterate in RANDOM order
```

### Strings (08)
```go
len("é") == 2   // bytes!     utf8.RuneCountInString("é") == 1     []rune(s) for characters
strings.Split / Join / Fields / Contains / TrimSpace / ReplaceAll / Cut      strconv.Atoi / Itoa
var sb strings.Builder; sb.WriteString("x"); sb.String()
```

### Interfaces and errors (10, 11)
```go
type Shape interface { Area() float64 }                  // anything with Area() satisfies it
switch v := s.(type) { case Rect: ...; case Circle: ... }
var ErrNotFound = errors.New("not found")
return fmt.Errorf("loading %s: %w", name, err)           // wrap with %w
if errors.Is(err, ErrNotFound) { }     errors.As(err, &target)
```

### Generics and iterators (12, 13)
```go
func Map[T, U any](xs []T, f func(T) U) []U { ... }
func Max[T cmp.Ordered](a, b T) T { ... }
type Stack[T any] struct { items []T }
for v := range seq { }                                    // seq is an iter.Seq[V] (Go 1.23)
```

### Concurrency (14–18)
```go
var wg sync.WaitGroup;  wg.Add(1);  go func() { defer wg.Done(); work() }();  wg.Wait()
ch := make(chan int);  go func() { ch <- 1; close(ch) }();  for v := range ch { }
select { case v := <-ch: ...; case <-time.After(time.Second): ...; case <-ctx.Done(): ... }
var mu sync.Mutex;  mu.Lock();  defer mu.Unlock()
ctx, cancel := context.WithTimeout(ctx, 2*time.Second);  defer cancel()
```

### Testing (19)
```go
func TestAdd(t *testing.T) { if got := Add(1, 2); got != 3 { t.Errorf("got %d, want 3", got) } }
for _, tc := range cases { t.Run(tc.name, func(t *testing.T) { ... }) }   // table-driven subtests
```

---

## 7. Practice and project

**Exercises.** `exercises/exercises.go` has 15 functions that return empty values (marked `TODO`).

```bash
go test ./exercises                 # starts RED: all 15 tests fail, with messages that say what is expected
go test ./exercises -run Ex05 -v    # work on ONE exercise
go test -race ./exercises           # also check for data races (exercises 13 and 15)
go test ./solutions                 # the finished versions: all green
```

The test file is the specification: read it to see exactly what each function must do. When all
15 are green you are done. Compare with `solutions/solutions.go` afterwards.

**Project.** `project-linkshort/` is a complete web service. See its README.

---

## 8. Where to go next

- [A Tour of Go](https://go.dev/tour/): the official interactive intro (browser).
- [Effective Go](https://go.dev/doc/effective_go): idioms and style; a bit dated but still the best short read.
- [Go by Example](https://gobyexample.com/): short runnable snippets per topic, good for lookups.
- [The Go standard library docs](https://pkg.go.dev/std) and `go doc` in your terminal.
- [Go Wiki: Code Review Comments](https://go.dev/wiki/CodeReviewComments): what reviewers look for.
- [Go Concurrency Patterns (talk)](https://go.dev/blog/pipelines) and the blog posts on [context](https://go.dev/blog/context).
- [Learn Go with Tests](https://quii.gitbook.io/learn-go-with-tests): a test-driven course.
- [Go Playground](https://go.dev/play/): run code in the browser.

**Suggested next steps after this kit:**

1. Extend `project-linkshort` (see its "Try extending it" list): SQLite storage, expiry, a web page, Docker.
2. Learn the most-used third-party tools: `golangci-lint` (linting), `cobra` (bigger CLIs), `chi` or `gin` (routers; you may not need them with Go 1.22+ routing), `sqlc` / `pgx` (databases), `testify` (assertions).
3. Rewrite a small script you already have (Python, shell) as a Go CLI and cross-compile it for another OS.
4. Compare with the sibling kits: `Rust/` (the other modern compiled language: memory safety without a GC), `Docker/` (ship your Go binary in a ~10 MB image), `SQL/` and `MongoDB/` (databases for your Go services).
