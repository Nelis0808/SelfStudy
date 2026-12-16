# Lesson 19 — Testing (built into Go)

Unlike the other lessons this one is a **package with tests**, not a `main` program.

```bash
go test ./lessons/19_testing                   # run the tests
go test -v ./lessons/19_testing                # verbose: list every test and subtest
go test -run TestSlugify/unicode ./lessons/19_testing   # run one subtest (regex)
go test -race -count=1 ./lessons/19_testing    # race detector, bypass the test cache
go test -cover ./lessons/19_testing            # coverage percentage
go test -bench=. -benchmem ./lessons/19_testing    # benchmarks (speed + allocations)
go test -fuzz=FuzzReverseWords -fuzztime=5s ./lessons/19_testing   # fuzzing: random inputs
```

Windows PowerShell: the same commands work; wrap a `-run` pattern with a `/` in quotes.

Read in this order:

1. `textutil.go` — the code under test (small on purpose).
2. `textutil_test.go` — every testing feature, each explained in a comment.

The rules Go gives you for free:

- A test file ends in `_test.go`. A test function is `func TestXxx(t *testing.T)`.
- Tests live **next to** the code and are compiled only by `go test`.
- No framework: `if got != want { t.Errorf(...) }` is the whole assertion library.
- `t.Errorf` marks failure and continues; `t.Fatalf` stops this test now.
