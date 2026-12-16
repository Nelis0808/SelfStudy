# Project: linkshort — a URL shortener web service

A complete small web service in about 600 lines of Go plus about 400 lines of tests, standard library only (no dependencies).
It uses almost everything from the lessons: structs and methods, interfaces, errors, maps, JSON,
`net/http`, mutexes, goroutines, `context`, signals and tests.

```text
POST /api/links          {"url": "https://go.dev/doc", "code": "godoc"}   -> 201 + JSON ("code" is optional)
GET  /api/links                                                           -> list all links
GET  /api/links/{code}                                                    -> one link with visit count
DELETE /api/links/{code}                                                  -> 204
GET  /{code}                                                              -> 302 redirect to the long URL (counts a visit)
GET  /healthz                                                             -> {"status":"ok"}
```

## Run it

From the `Go/` folder (the one with `go.mod`):

```bash
go run ./project-linkshort/cmd/linkshort -data project-linkshort/data/links.json
```

It listens on `127.0.0.1:8080`. In a **second terminal** (Linux/macOS/WSL):

```bash
curl -s -X POST localhost:8080/api/links -d '{"url":"https://go.dev/doc","code":"godoc"}'
curl -i localhost:8080/godoc            # 302, Location: https://go.dev/doc
curl -s localhost:8080/api/links/godoc  # hits: 1
curl -s localhost:8080/api/links
curl -s -X DELETE localhost:8080/api/links/godoc -w "%{http_code}\n"
```

Windows PowerShell:

```powershell
Invoke-RestMethod -Method Post -Uri http://localhost:8080/api/links -ContentType application/json -Body '{"url":"https://go.dev/doc","code":"godoc"}'
Invoke-RestMethod http://localhost:8080/api/links/godoc
Invoke-RestMethod http://localhost:8080/api/links
```

Stop the server with **Ctrl+C**: it finishes running requests, saves the visit counts to the data file and exits.
Start it again with the same `-data` file and your links are still there.

Flags: `-addr 127.0.0.1:8080`, `-base-url http://localhost:8080` (used in `short_url`), `-data path.json` (omit it to keep links in memory only).
To make it reachable from other machines use `-addr 0.0.0.0:8080` (and think about security first: there is no login).

## Test it

```bash
go test ./project-linkshort/...                  # all tests
go test -race -cover ./project-linkshort/...     # with the race detector and coverage
go test -v -run TestConcurrent ./project-linkshort/...
```

The server tests use `net/http/httptest`: requests go straight into the handler, no network
or port needed, so they run in milliseconds.

## Where to read (in this order)

| File | What to notice | Lessons |
|---|---|---|
| `internal/store/store.go` | A struct protected by a `sync.RWMutex`; sentinel errors; functional options (`WithFile`, `WithClock`); links returned **by value**; atomic file save (temp file + rename); `crypto/rand` for unguessable codes | 05, 07, 09, 11, 16, 20 |
| `internal/store/store_test.go` | Table-driven tests, an injected clock and code generator for determinism, a persistence test with `t.TempDir()`, a concurrency test (run with `-race`) | 19 |
| `internal/server/server.go` | Go 1.22 routing patterns (`GET /{code}`), the `LinkStore` interface **defined by the consumer**, one function that maps errors to HTTP status codes, middleware (logging, panic recovery), `MaxBytesReader`, `DisallowUnknownFields` | 10, 11, 21 |
| `internal/server/server_test.go` | `httptest`, a generic `decode[T]` helper, a fake store that proves the interface is useful, a test that internal errors never leak to clients | 12, 19, 21 |
| `cmd/linkshort/main.go` | Flags, `signal.NotifyContext`, graceful shutdown, a background autosave goroutine with a ticker, `run() error` pattern so `defer` works | 14, 15, 17, 22 |

Why `internal/`? Go refuses to let code **outside** this project import anything below an `internal/`
folder, so you can change it freely without breaking other people. `cmd/<name>/main.go` is the standard
place for a program's `main` package.

## Design decisions worth discussing

- **Visit counts are saved every 30 seconds and on shutdown, not on every redirect.** That keeps redirects fast. The price: a crash (power loss) can lose up to 30 s of visit counts. Creating and deleting links is saved immediately.
- **302, not 301.** A 301 is cached by browsers forever, so deleting or changing a link would not work for visitors who already used it.
- **Random 7-character base-62 codes** give 62^7 ≈ 3.5 trillion combinations, and the store retries on the rare collision.
- **Only `http` and `https` URLs** are accepted. Otherwise `javascript:` or `file:` links could be shortened and abused.

## Try extending it

1. `PUT /api/links/{code}` to change the target URL.
2. Expiry: an optional `"expires_in": "24h"` field; expired links return `410 Gone`.
3. Rate limiting per client IP (a map of `golang.org/x/time/rate`-style limiters, or write a token bucket with a ticker).
4. Replace the JSON file with SQLite (`modernc.org/sqlite`, pure Go) behind the same `LinkStore` interface. The server does not change.
5. A tiny HTML page at `/` with a form (`html/template`, `embed`).
6. A Dockerfile with a multi-stage build that produces a ~10 MB image (`FROM golang`, then `FROM scratch`; see the `Docker/` kit in this repo).
