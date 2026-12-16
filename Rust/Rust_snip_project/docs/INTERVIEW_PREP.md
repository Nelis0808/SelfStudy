# Interview prep

Use this after you have worked through [LEARNING_GUIDE.md](LEARNING_GUIDE.md). Rehearse
**out loud**. Interviewers care much more about whether you understand your project than
how big it is.

## 1. The 30-second pitch

> "Snip is a link shortener with click analytics. I built the backend in Rust with axum and
> SQLite, and a React and TypeScript dashboard on top. It has API-key authentication, input
> validation, rate limiting, integration tests, CI and Docker. I built it to learn how a
> complete web service fits together, from the SQL schema to the chart in the browser."

## 2. A 3-minute demo script

1. **Show the dashboard.** "This is the owner's view. I paste the API key once; it is kept in the browser."
2. **Create a link** with a custom code, then try the same code again: show the 409 message ("the database's UNIQUE constraint guarantees this, even under concurrent requests").
3. **Try an invalid URL** such as `javascript:alert(1)` ("validation only allows http and https").
4. **Open the short link** in a new tab and refresh the dashboard: the click count increased.
5. **Open Stats:** daily chart, referrers.
6. **Show the code:** open `build_app` in `lib.rs` ("this is the map of the whole backend") and
   `tests/api.rs` ("one test tells the product's story").
7. **Mention CI:** run `cargo test` live, it finishes in under a second.

Have these ready beforehand: backend running, a few links with clicks (use the curl commands
from the README), the repo open in your editor.

## 3. Questions about *this* project

**Walk me through what happens when someone clicks a short link.**
Request hits axum. The rate limiter counts it. The handler looks up the code in SQLite, inserts a
row into `clicks`, and answers 307 with the target in the `Location` header. If saving the click
fails, we log it and still redirect.

**Why Rust?**
Safety and performance without a garbage collector, one small binary to deploy, and the compiler
catches whole classes of bugs. I also wanted to learn it properly. I would pick the language the
team already uses for a real product.

**Why SQLite? Would it scale?**
For one server it is excellent and removes setup. For multiple servers writing concurrently I would
move to PostgreSQL; sqlx supports it and most queries would carry over.

**How do you prevent duplicate short codes?**
A `UNIQUE` constraint. I insert and handle the constraint violation (409 for custom codes, retry
for generated ones). Checking first would have a race condition.

**How is the API secured?**
Shared API key in a header, compared in constant time; secrets only from environment variables;
parameterised SQL; validation that only allows http/https URLs; rate limiting; CORS restricted to a
configured origin; no IP addresses stored.

**What are the weaknesses?**
Be honest, it impresses people: one shared key instead of user accounts; in-memory rate limiter
that does not work across several servers; clicks counted synchronously; crawlers counted as
clicks; no link expiry. Then say what you would do next (see README, Known limitations).

**How did you test it?**
Unit tests for pure logic (validation, rate limiter) and integration tests that send real HTTP
requests into the app with an in-memory database: the full create, redirect, stats flow, auth,
conflict, validation errors, delete cascade, rate limiting. The frontend's pure helper has tests too.
CI runs formatting, clippy with warnings as errors, and the tests on each push.

**How would you add user accounts?**
Users table with argon2 password hashes; login returns a session cookie or JWT; an auth
middleware puts the user id in the request; `links.user_id` foreign key; every query filters by
the current user. The existing API-key middleware is the model for it.

**How would you handle 100x more traffic?**
Measure first. Likely steps: PostgreSQL, cache hot `code -> url` lookups in memory, record clicks
asynchronously in batches, several instances behind a load balancer, rate limiting in Redis.

**What was the hardest bug or decision?**
Pick something real from your own work on it. Safe, true candidates from this codebase: choosing
307 vs 301 so clicks are counted; the in-memory SQLite database being per-connection (tests
needed `max_connections(1)`); a fixed-window limiter's burst weakness.

## 4. General Rust questions you can answer using this code

| Question | Point at |
|---|---|
| What is ownership/borrowing? | `&SqlitePool` parameters in `db.rs`: functions borrow the pool, they do not own it |
| How do you handle errors in Rust? | `AppError` + `?` + `thiserror` in `error.rs` |
| What is a trait? | `IntoResponse` implemented for `AppError` |
| How do you share state between threads? | `Arc<Mutex<..>>` in `rate_limit.rs` |
| What is `async`? | handlers and `db.rs` functions |
| How do you test? | `#[cfg(test)]` modules and `tests/api.rs` |

## 5. General React/TypeScript questions

| Question | Point at |
|---|---|
| State vs props? | `App.tsx` owns state, passes props to children |
| What does `useEffect` do? | loads links in `App.tsx`, stats in `StatsPanel.tsx` |
| Why TypeScript? | `types.ts` mirrors the API; typos become compile errors |
| How do you avoid a stale/leaky fetch? | `cancelled` flag in `StatsPanel.tsx` |
| How does the frontend reach the API in dev? | Vite proxy in `vite.config.ts` |

## 6. Honest framing

Say what it is: a **learning project that follows production practices**, not a production
product. Say what you wrote yourself and what you learned. If you used AI assistance, be upfront
and be ready to explain every part; the point of the learning guide is that you can.

## 7. Before the meeting checklist

- [ ] Backend and dashboard run on your machine from a clean clone (try it once!)
- [ ] `cargo test` and `npm test` pass
- [ ] Repo pushed to GitHub with the README rendering and the screenshot visible; CI passing on GitHub
- [ ] You can explain `lib.rs`, `redirect.rs`, `db.rs`, `error.rs` and `App.tsx` without looking
- [ ] You have done at least two exercises from Part 6 of the learning guide, ideally one you can mention
- [ ] You have 2 limitations and 2 next steps ready
