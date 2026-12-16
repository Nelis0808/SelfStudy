# Snip: a link shortener with click analytics

Turn a long URL into a short one (`https://snip.example/rust`), send visitors on to the
real page, and see **how many people clicked, when, and where they came from**.

![Snip dashboard](docs/screenshot.png)

A small but complete full-stack project: a **Rust** REST API, a **SQLite** database and a
**React + TypeScript** dashboard, with tests, CI and Docker.

| | |
|---|---|
| **Backend** | Rust, [axum](https://docs.rs/axum) (web), [sqlx](https://docs.rs/sqlx) (SQL), SQLite, tokio (async) |
| **Frontend** | React 19, TypeScript, Vite, plain CSS |
| **Quality** | 17 Rust tests (unit + integration), 5 frontend tests, `clippy -D warnings`, GitHub Actions CI |
| **Ops** | Multi-stage Dockerfiles, `docker compose`, health check, graceful shutdown, config via env vars |

## What it demonstrates

- **REST API design**: resources, correct status codes (201, 204, 401, 404, 409, 422, 429), JSON errors.
- **Relational data**: two tables, a foreign key with `ON DELETE CASCADE`, an index, SQL aggregation (`GROUP BY`), migrations.
- **Security basics**: API-key auth with constant-time comparison, input validation (only `http(s)` URLs), parameterised SQL (no injection), rate limiting, CORS, no IP addresses stored, secrets only from environment.
- **Rust**: ownership and shared state (`Arc`, `Mutex`), custom error enum with `thiserror`, traits (`IntoResponse`), library + thin binary split, async/await.
- **Testing**: integration tests that drive the whole HTTP app against an in-memory database.
- **React + TypeScript**: components, props, state, effects, typed API client, a hand-built chart.
- **DevOps**: CI pipeline, containers, 12-factor configuration.

## Quick start

You need [Rust](https://rustup.rs) (recent stable) and [Node.js](https://nodejs.org) (20+).

**1. Start the backend** (terminal 1):

```bash
cd backend
API_KEY=my-secret-key cargo run
# listening on http://0.0.0.0:3000   (creates snip.db on first run)
```

**2. Start the dashboard** (terminal 2):

```bash
cd frontend
npm install
npm run dev
# open http://localhost:5173 and paste "my-secret-key" into the API key box
```

**3. Try it**: create a link in the dashboard, open the short URL in a new tab, and press
**Stats**. The click appears in the chart.

Or run everything in containers:

```bash
cp .env.example .env      # then edit API_KEY
docker compose up --build
# dashboard: http://localhost:8080    short links + API: http://localhost:3000
```

## Using the API directly

```bash
KEY=my-secret-key

# create (random code)
curl -X POST localhost:3000/api/links -H "x-api-key: $KEY" -H "content-type: application/json" \
     -d '{"url": "https://www.rust-lang.org"}'

# create (your own code)
curl -X POST localhost:3000/api/links -H "x-api-key: $KEY" -H "content-type: application/json" \
     -d '{"url": "https://www.rust-lang.org", "custom_code": "rust"}'

curl -i localhost:3000/rust                                   # 307 redirect (public, counted)
curl -H "x-api-key: $KEY" localhost:3000/api/links/rust/stats # analytics
```

Full reference: [docs/API.md](docs/API.md).

## Run the tests

```bash
cd backend  && cargo test                                  # 17 tests
cd frontend && npm test                                    # 5 tests
cd backend  && cargo fmt --check && cargo clippy --all-targets -- -D warnings
cd frontend && npm run typecheck
```

## Project layout

```
snip/
├── README.md                    you are here
├── docs/
│   ├── LEARNING_GUIDE.md        START HERE if you are learning: a guided tour of every file
│   ├── ARCHITECTURE.md          diagrams: components, request flow, data model
│   ├── API.md                   every endpoint with examples
│   ├── DECISIONS.md             why each technology/design choice was made
│   ├── INTERVIEW_PREP.md        pitch, demo script, likely questions and answers
│   └── screenshot.png
├── backend/                     Rust API
│   ├── migrations/0001_init.sql the database schema
│   ├── src/
│   │   ├── main.rs              startup only
│   │   ├── lib.rs               builds the app (routes + middleware)
│   │   ├── config.rs            environment settings
│   │   ├── error.rs             one error type -> HTTP responses
│   │   ├── models.rs            data structures
│   │   ├── validation.rs        URL/code checks, random code generator
│   │   ├── db.rs                ALL SQL lives here
│   │   ├── routes/              links.rs, redirect.rs, stats.rs, health.rs
│   │   └── middleware/          auth.rs, rate_limit.rs
│   └── tests/api.rs             integration tests
├── frontend/                    React + TypeScript dashboard
│   └── src/
│       ├── App.tsx              state + layout
│       ├── api.ts, types.ts     typed client for the backend
│       ├── utils.ts (+ test)    pure helper functions
│       └── components/          ApiKeyBar, CreateLinkForm, LinkTable, StatsPanel
├── Dockerfile(s), docker-compose.yml, .env.example
└── .github/workflows/ci.yml     fmt + clippy + tests on every push
```

## Known limitations (deliberate, to keep the project small)

- **One shared API key** instead of user accounts. Anyone with the key can manage all links.
  Next step: users table, password hashing (argon2), sessions or JWT, links owned per user.
- **SQLite** is perfect for one server; for many servers you would move to PostgreSQL
  (the SQL in `db.rs` is almost portable; sqlx supports Postgres).
- **Rate limiter is in memory**, so each server instance counts separately. Use Redis for a cluster.
- Clicks are written synchronously on the redirect path. At high traffic, batch them in a background task.
- No bot filtering: crawlers that follow links are counted as clicks.

See [docs/DECISIONS.md](docs/DECISIONS.md) for the reasoning behind these trade-offs.

## License

MIT
