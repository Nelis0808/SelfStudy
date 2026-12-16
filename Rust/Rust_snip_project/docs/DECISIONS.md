# Design decisions

Each entry: what was chosen, why, what the alternative was, and when you would change it.
These are good answers to "why did you...?" in an interview.

## Rust + axum for the backend
- **Why:** memory-safe, fast, one small binary, and the compiler catches many bugs before runtime.
  axum is maintained by the tokio team, is built on the widely used `tower` middleware
  ecosystem, and uses ordinary `async fn`s as handlers.
- **Alternatives:** Node/Express or Python/FastAPI are quicker to write; Go is a close match.
- **Trade-off:** Rust has a steeper learning curve and slower compile times.

## SQLite instead of PostgreSQL
- **Why:** zero setup (a single file), perfect for one server, and it keeps the project easy to run.
  Its read speed is far more than a project of this size needs.
- **Change when:** you need several app servers writing at once, or managed backups/replication.
  sqlx supports PostgreSQL, and most SQL here would carry over (date functions would not).

## sqlx with plain SQL instead of an ORM
- **Why:** you can see every query, there is no hidden magic, and SQL is a transferable skill.
  Values are always passed as bound parameters (`?`), which prevents SQL injection.
- **Trade-off:** queries are checked when they run, not when they compile. sqlx can check them at
  compile time with the `query!` macro, but that needs a live database during the build, which
  complicates CI and Docker, so this project uses the runtime-checked `query_as`. The
  integration tests exercise every query.

## Library + binary split (`lib.rs` + `main.rs`)
- **Why:** tests in `tests/` can only import a library. Splitting lets them build the real
  `Router` and send requests without opening a network port.

## One `AppError` enum
- **Why:** one place decides how each failure maps to an HTTP status. Handlers stay short
  because of `?`. Adding a new error is one enum variant plus one match arm.

## API key instead of user accounts
- **Why:** the goal is a small, understandable project. A shared secret demonstrates
  authentication middleware without needing password hashing, sessions and a users table.
- **Comparison is constant time** so response timing leaks nothing about the key.
- **Change when:** more than one person uses it. Add users, argon2 password hashes, JWT or
  session cookies, and a `user_id` column on `links`.

## 307 Temporary Redirect, not 301
- **Why:** browsers cache 301/308 forever. After the first visit they would go straight to the
  target and the click would never reach our server, so it would not be counted.
- **Trade-off:** slightly more traffic for us, and search engines treat 307 as "not permanent".

## Random 7-character codes, with a database uniqueness guarantee
- 62 characters ^ 7 positions is about 3.5 trillion combinations, so collisions are rare.
- We do **not** check "does it exist?" before inserting (that has a race condition). We insert and
  let the `UNIQUE` constraint reject duplicates, then retry with a new code (max 5 times).

## Hand-written rate limiter (fixed window, in memory)
- **Why:** about 40 lines, and it teaches `Arc<Mutex<..>>`. Production crates such as
  `tower_governor` exist and are the better choice for real deployments.
- **Known weakness:** a client can send up to 2x the limit around a window boundary.
- **Behind a proxy** every request appears to come from the proxy's IP, so with `TRUST_PROXY=true`
  we read `X-Forwarded-For`. That header can be forged, so it is **off by default**.

## We do not store IP addresses
- Referrer and user agent are enough for the dashboard. Not storing IPs avoids personal-data
  obligations (GDPR) and a lot of risk.

## Validation: only `http` and `https`
- Without it, someone could shorten `javascript:...` or `file://...` URLs. Length limits protect
  the database. Custom codes are restricted to a safe alphabet and reserved words are blocked.

## React + TypeScript, no extra libraries
- **Why:** React is the most common frontend skill; TypeScript catches typos in the data
  shapes shared with the backend. State is plain `useState`/`useEffect`, so there is no extra
  concept to learn (no Redux, no React Query).
- **Chart without a chart library:** the 14 bars are `<div>`s with a percentage height. It is
  about 15 lines, fully understandable, and has no dependency. Use Recharts or similar once
  you need tooltips, zooming or several chart types.
- **Trade-off:** no router (one page), no data-caching library, so the list is re-fetched after changes.

## Plain CSS with variables
- No framework to learn; colours live in `:root` and there is an automatic dark mode.

## Clicks recorded on the request path
- Simple and always consistent. If saving fails we log it and **still redirect**: analytics
  must never break the product.
- **Change when:** traffic is high. Send clicks to a channel and insert them in batches from a
  background task.
