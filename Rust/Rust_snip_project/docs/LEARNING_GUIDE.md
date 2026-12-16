# Learning guide

A guided tour of Snip, written so that you can **explain every file** in a meeting.
Plan on 4 to 6 hours spread over a few sessions. Do the **Try it** steps: reading is not
enough, you learn by changing things and watching what breaks.

Tip: keep the app running (README, Quick start) in a second window while you read.

**Reading order**

1. Part 1: the mental model (15 min, no code)
2. Part 2: Rust ideas used here (30 min)
3. Part 3: backend tour (2 hours)
4. Part 4: SQL (20 min)
5. Part 5: frontend tour (1.5 hours)
6. Part 6: exercises, Part 7: self-test, Part 8: glossary

---

## Part 1: The mental model

Snip has three programs that talk over **HTTP** (requests and responses):

```
browser (React app)  --HTTP/JSON-->  Rust server  --SQL-->  SQLite file
```

- A **request** has a *method* (GET = read, POST = create, DELETE = delete), a *path*
  (`/api/links`), *headers* (`x-api-key: ...`) and sometimes a *body* (JSON text).
- A **response** has a *status code* (200 OK, 201 Created, 404 Not Found...), headers, and a body.
- **JSON** is text for structured data: `{"url": "https://example.com"}`.
- A **REST API** means: things are *resources* with URLs (`/api/links/rust`), and the HTTP
  method says what to do with them.
- A **redirect** is a response with status 307 and a `location` header. The browser then
  automatically visits that location. That is the whole trick of a link shortener.

The product in one sentence: **store `code -> url`; when someone visits `/code`, write down the
visit and redirect.** Everything else (login key, validation, dashboard, charts) is built around
that.

**Try it:** run `curl -i localhost:3000/health` and read the raw response. Then
`curl -i localhost:3000/api/links` (401) and again with `-H "x-api-key: my-secret-key"` (200).

---

## Part 2: Rust ideas used here

You already know the basics from your own `Rust/` kit. Here is where each one shows up.

| Idea | Where in Snip | Your lesson |
|---|---|---|
| Structs and `derive` | `models.rs`, `config.rs` | 08 |
| Enums and `match` | `AppError` in `error.rs`; the `match` in `db::insert_link` | 09 |
| `Result` and `?` | every handler; `?` means "if this failed, return the error now" | 11 |
| Custom error with `thiserror` | `error.rs` | 11 |
| Traits | `IntoResponse` (turns a value into an HTTP response), `FromRow` | 12 |
| Modules | `routes/`, `middleware/` | 15 |
| `Arc` and `Mutex` | `RateLimiter` | 16, 17 |
| Tests | `#[cfg(test)]` blocks and `tests/api.rs` | 18 |
| Closures and iterators | `links.into_iter().map(...).collect()` in `routes/links.rs` | 14 |

### New: `async` / `await` (the one genuinely new concept)

A web server waits a lot (for the network, for the database). `async fn` marks a function that can
**pause** at an `.await` and let the server work on other requests meanwhile. You can read
`.await` as "wait here for this to finish, but don't block everyone else".

```rust
let link = db::get_link(&pool, "rust").await?;
//                                      ^^^^^^ pause until the database answers
//                                            ^ and if it failed, return the error
```

Rules of thumb: you can only `.await` inside an `async fn`; `#[tokio::main]` on `main` starts the
runtime that runs all of them. Never hold a `std::sync::Mutex` guard across an `.await`
(see the comment in `rate_limit.rs`).

### New: extractors

axum reads the **types of a handler's arguments** and fills them from the request:

```rust
pub async fn delete(
    State(state): State<AppState>,   // shared app data
    Path(code): Path<String>,        // the {code} part of the URL
) -> Result<StatusCode, AppError>    // what we send back
```

`Json(body): Json<CreateLink>` parses the request body as JSON into your struct. If it does not
match, axum answers 4xx for you. This is why handlers contain so little code.

---

## Part 3: Backend tour (follow one request)

Open the files in this order. Each section says what to notice.

### 3.1 `Cargo.toml`
Every dependency has a comment saying why it is there. Note that there are only about 10 runtime
dependencies. Fewer dependencies means fewer things to understand.

### 3.2 `src/main.rs` (45 lines)
Starts logging, reads config, opens the database, builds the app, listens on a port, and shuts
down cleanly on Ctrl+C. It holds **no logic**, on purpose.

### 3.3 `src/config.rs`
Settings come from environment variables, so the same program runs on your laptop and in Docker
without recompiling. `API_KEY` has no default: **fail at startup rather than run unprotected**.

> **Try it:** run `cargo run` without `API_KEY`. Read the error. Then set `API_KEY=short` and
> read the second error.

### 3.4 `src/lib.rs`: the heart
Read `build_app` slowly. It lists every route and every middleware layer, so it is the map of the
whole backend.

- `.route("/{code}", get(redirect::follow))` is the catch-all for short links.
- `.nest("/api", api)` puts the management routes under `/api`.
- `route_layer(... require_api_key)` protects only the `/api` routes.
- The final `.layer(...)` calls wrap everything. **Last added = runs first.**
- `AppState` is the bundle (database pool, config, limiter) passed to all handlers.

> **Try it:** in `build_app`, move the `/health` route into the `api` router. Run the tests.
> Which test fails and why? Undo.

### 3.5 `src/routes/redirect.rs`: the core feature
About 20 lines of real logic: look up the code, save a click, redirect. Notice:
1. A failed click-save is **logged but does not stop the redirect**.
2. `Redirect::temporary` sends **307**. The comment explains why not 301.

> **Try it:** `curl -i localhost:3000/rust` and look at the `location` header. Now open the same
> link in your browser and press Stats in the dashboard: the count goes up by one.

### 3.6 `src/routes/links.rs`: create, list, get, delete
Read `create`. Flow: validate URL, then either use the custom code or generate one (with retries),
then return `201` plus the link. Look at how **a duplicate code is detected**: not by checking
first, but by letting the database reject it (see `db::insert_link`).

### 3.7 `src/validation.rs`
Pure functions with tests next to them. Notice why `javascript:` URLs are rejected: a shortener
that redirects to them could be abused to run scripts. This is a real class of bug.

> **Try it:** change `RESERVED_CODES` to remove `"api"` and run `cargo test`. Which test fails?

### 3.8 `src/db.rs`: all the SQL
Every function takes `&SqlitePool` and returns a `Result`. Notice:
- `.bind(code)` fills the `?` placeholder. **Never** build SQL with `format!` and user input.
  (The only `format!` in this file inserts a constant string.)
- `connect()` runs the migrations, so a fresh machine sets itself up.
- `stats_for` uses `GROUP BY` to aggregate (see Part 4).

### 3.9 `src/error.rs`
The `AppError` enum lists every way a request can fail. `impl IntoResponse` maps each to a status
code and a JSON body. `#[from] sqlx::Error` lets `?` convert database errors automatically.
Note that internal database messages are **logged but not sent to the client**.

### 3.10 `src/middleware/auth.rs`
A middleware receives the request and decides: stop with an error, or call `next.run(request)`
to continue. Here: if the `x-api-key` header does not match, answer 401. The
`constant_time_eq` function is explained in its comment.

### 3.11 `src/middleware/rate_limit.rs`
A `HashMap` from client address to `(window start, count)`, behind `Arc<Mutex<..>>`. Two tests
at the bottom show how to test time-based logic with a very short window.

### 3.12 `tests/api.rs`
These are the best documentation of how the API behaves. Each test creates a **fresh in-memory
database**, sends requests with `oneshot`, and checks status codes and JSON. Read
`create_redirect_and_stats_flow`: it is the product's story in 20 lines.

> **Try it:** run `cargo test -- --nocapture`. Then break something on purpose (for example change
> `StatusCode::CREATED` to `OK` in `links.rs`) and see the failing test message. Undo.

---

## Part 4: SQL in 20 minutes

Open `migrations/0001_init.sql`.

- `CREATE TABLE` defines columns and types. `PRIMARY KEY AUTOINCREMENT` gives each row a unique id.
- `UNIQUE` on `code`: the database refuses duplicates.
- `REFERENCES links(id) ON DELETE CASCADE`: a **foreign key**. Each click belongs to a link;
  deleting the link deletes its clicks.
- `CREATE INDEX`: like a book's index, it makes lookups by `(link_id, clicked_at)` fast.

The most interesting query, from `db::stats_for`:

```sql
SELECT date(clicked_at) AS day, COUNT(*) AS clicks
FROM clicks
WHERE link_id = ? AND clicked_at >= datetime('now', '-14 days')
GROUP BY day
ORDER BY day
```

Read it as: *take this link's clicks from the last 14 days, put them into one bucket per calendar
day, count each bucket, sort by day.*

> **Try it:** `sqlite3 backend/snip.db` (or any SQLite viewer), then run
> `SELECT * FROM clicks;` and the query above with a real `link_id`.

---

## Part 5: Frontend tour

### 5.1 TypeScript in 5 minutes
TypeScript is JavaScript plus **types**. You write `url: string` and the compiler stops you
from passing a number. Types disappear when the app is built, so they cost nothing at runtime.

- `interface Link { code: string; click_count: number }`: a shape of data (see `types.ts`).
- `string | null`: either a string or null.
- `custom_code?: string`: optional.
- `Promise<Link[]>`: "a Link array that will arrive later" (the async idea again).

### 5.2 React in 10 minutes
- A **component** is a function that returns HTML-like markup (JSX): `function LinkTable(...) { return <table>...</table>; }`.
- **Props** are a component's inputs: `<StatsPanel apiKey={key} code="rust" />`.
- **State** is a value the component remembers: `const [links, setLinks] = useState<Link[]>([])`.
  Calling `setLinks(...)` makes React **re-draw** the component with the new value. Never
  change state variables directly.
- **`useEffect`** runs code after drawing, for things like fetching data. Its second argument
  is the list of values it depends on: it re-runs when they change.
- **Data flows down** (parent passes props), **events flow up** (the parent passes a function
  like `onCreated`, the child calls it).

### 5.3 Files, in order

| File | What to notice |
|---|---|
| `src/types.ts` | The same shapes as `backend/src/models.rs`. Backend and frontend agree through these. |
| `src/api.ts` | The **only** place that calls `fetch`. Adds the API key header, turns errors into `ApiError`. |
| `src/App.tsx` | Owns the state (key, links, selected link). Look at `refresh` and the `useEffect` that calls it. |
| `src/components/ApiKeyBar.tsx` | Simplest component: a form with one input. |
| `src/components/CreateLinkForm.tsx` | A *controlled form*: state is the source of truth for each input. Shows backend errors. |
| `src/components/LinkTable.tsx` | Pure display from props. Copy button uses the browser clipboard API. |
| `src/components/StatsPanel.tsx` | Fetches on mount; the `cancelled` flag avoids updating an unmounted component. The chart is `<div>`s with `height: X%`. |
| `src/utils.ts` + `utils.test.ts` | Pure functions are the easiest code to test. `fillMissingDays` fills the chart's empty days. |
| `vite.config.ts` | The dev proxy: `/api` goes to port 3000. |

> **Try it:** in `StatsPanel.tsx` change `CHART_DAYS` to 7. Save and watch the browser update
> instantly (hot reload). The backend still sends 14 days of data, but
> `fillMissingDays` builds a list of only the last 7 and looks up counts in it.
> (Think: why is that still correct? What happens to the older days?)

---

## Part 6: Exercises (easy to hard)

Do these in order; each one is the kind of change you might be asked about.

1. **Easy:** add a `GET /api/links/{code}` call to the frontend `api.ts` (the backend route already exists).
2. **Easy:** show a "Copied!" message for 3 seconds instead of 1.5.
3. **Medium (backend):** add an optional `title` to links (`title: Option<String>`).
   Needs a new migration `0002_add_title.sql` (`ALTER TABLE links ADD COLUMN title TEXT;`), a field in
   `Link`, `LinkView` and `CreateLink`, an updated `LINK_SELECT` and `insert_link`, and a test.
4. **Medium (frontend):** add a text filter above the link table that hides rows not matching the typed text.
5. **Medium:** make links expire: add an `expires_at` column; `redirect::follow` returns `410 Gone` after it.
6. **Hard:** add a "browser" breakdown to the stats (parse the stored `user_agent`), in the API and as a second list in the dashboard.
7. **Hard:** replace the in-memory rate limiter with the `tower_governor` crate and compare.
8. **Hard:** swap SQLite for PostgreSQL. What breaks? (Hint: `datetime('now')`, `AUTOINCREMENT`, the `?` placeholders.)

When you finish an exercise, run `cargo test`, `cargo clippy`, and `npm run typecheck`.

---

## Part 7: Self-test

Cover the answers and try to explain each in your own words.

1. **Why does a short-link redirect use 307 instead of 301?**
   Browsers cache permanent redirects, so later visits would skip the server and not be counted.
2. **How do you stop two users from getting the same custom code at the same moment?**
   A `UNIQUE` constraint in the database. The insert of the second one fails and we answer 409. Checking first and inserting second has a race condition.
3. **What is SQL injection and how does this code avoid it?**
   Putting user input into SQL text so it changes the query. We pass values with `.bind()`, so they are always data, never SQL.
4. **Why is `lib.rs` separate from `main.rs`?**
   So integration tests can build the same app without a network listener.
5. **What does `?` do?**
   If the value is `Err`, return it (converted to the function's error type) immediately; otherwise unwrap the `Ok`.
6. **Why `Arc<Mutex<HashMap>>` in the rate limiter?**
   Many requests run at once on several threads. `Arc` lets them all own the same map; `Mutex` lets only one change it at a time.
7. **What happens if saving a click fails?**
   It is logged and the visitor is redirected anyway.
8. **Why does the API return `clicks_by_day` without empty days?**
   SQL only returns rows that exist; filling gaps is a presentation concern, so the frontend does it (`fillMissingDays`).
9. **Why is the API key compared in constant time?**
   A normal comparison stops at the first wrong byte, so timing could leak how much of a guess was right.
10. **What is CORS, and do we need it?**
    A browser rule that stops a page from one origin calling an API on another unless the API allows it. In development the Vite proxy makes everything one origin; the CORS layer is there for deployments where the frontend is hosted separately.
11. **What is the difference between props and state?**
    Props come from the parent and are read-only; state is owned by the component and changing it re-renders.
12. **What would you change first to support many users?**
    Accounts and login, a `user_id` on links, and PostgreSQL if several servers are needed.

---

## Part 8: Glossary

| Term | Meaning |
|---|---|
| **API** | The set of URLs a program offers to other programs |
| **Async** | Code that can pause while waiting, letting other work run |
| **Middleware** | Code that runs before handlers, on every request |
| **Extractor** | An axum handler argument that is filled from the request |
| **Migration** | A versioned SQL file that changes the database structure |
| **Pool** | A set of reusable database connections |
| **Foreign key** | A column that points at a row in another table |
| **Index** | A lookup structure that makes queries on some columns fast |
| **Referrer** | The page the visitor was on when they clicked the link |
| **CORS** | Browser rule about calling APIs on a different origin |
| **Rate limiting** | Capping requests per client per time period |
| **JSX** | HTML-like syntax inside TypeScript/JavaScript for React components |
| **Props / State** | A component's inputs / a component's memory |
| **Hot reload** | The dev server updates the browser when you save a file |
| **CI** | Automatic checks that run on every push |
