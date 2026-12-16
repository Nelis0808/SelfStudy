# Architecture

## The big picture

```mermaid
flowchart LR
    Visitor["Visitor's browser"] -- "GET /rust" --> API
    Owner["You in the dashboard"] -- "HTTP + x-api-key" --> UI["React app<br/>(Vite dev server / nginx)"]
    UI -- "/api/* (proxied)" --> API["Rust API<br/>(axum)"]
    API -- "SQL (sqlx)" --> DB[("SQLite file")]
    API -- "307 redirect" --> Visitor
```

Two kinds of users:

- **Visitors** only ever hit `GET /{code}`. It is public and must be fast and reliable.
- **The owner** uses the dashboard, which calls `/api/*` with the secret API key.

In development the browser talks to the Vite dev server (port 5173), which forwards `/api`
to the backend (port 3000). In Docker, nginx does the same job. Because the browser only
ever talks to *one origin*, there are no CORS headaches (CORS is still configured for
cases where the frontend is hosted separately).

## What happens on `GET /rust` (the important request)

```mermaid
sequenceDiagram
    participant B as Browser
    participant T as TraceLayer (logging)
    participant C as CORS layer
    participant R as Rate limiter
    participant H as redirect::follow
    participant D as SQLite
    B->>T: GET /rust
    T->>C: pass on
    C->>R: pass on
    R->>R: count request for this IP (429 if over limit)
    R->>H: allowed
    H->>D: SELECT id, target_url WHERE code = 'rust'
    D-->>H: (1, "https://github.com/rust-lang/rust")
    H->>D: INSERT INTO clicks (link_id, referrer, user_agent)
    H-->>B: 307 Temporary Redirect, Location: https://github.com/...
```

For `/api/*` routes there is one more step between the rate limiter and the handler:
`require_api_key`, which answers 401 if the header is wrong.

Code: `build_app` in `backend/src/lib.rs` wires this up. Layers added **last** run **first**.

## Backend modules and who may call whom

```mermaid
flowchart TD
    main["main.rs<br/>startup"] --> lib["lib.rs<br/>build_app, AppState"]
    lib --> routes["routes/*<br/>HTTP handlers"]
    lib --> mw["middleware/*<br/>auth, rate_limit"]
    routes --> validation["validation.rs"]
    routes --> db["db.rs<br/>all SQL"]
    db --> models["models.rs"]
    routes --> error["error.rs"]
    mw --> error
```

The rule: **handlers never write SQL; `db.rs` never knows about HTTP.** Each layer can be read,
tested and changed on its own.

## Data model

```mermaid
erDiagram
    LINKS ||--o{ CLICKS : "has many"
    LINKS {
        integer id PK
        text code UK "short code, UNIQUE"
        text target_url
        text created_at
    }
    CLICKS {
        integer id PK
        integer link_id FK "ON DELETE CASCADE"
        text clicked_at
        text referrer "nullable"
        text user_agent "nullable"
    }
```

- The `UNIQUE` constraint on `links.code` is what guarantees no two links share a code, even if
  two requests arrive at the same instant. The application catches the database error and turns it
  into a 409.
- The index `(link_id, clicked_at)` makes the stats queries fast.
- Click counts are **computed** with `COUNT(*)` rather than stored in a counter column. That
  can never get out of sync, and it is fast enough at this scale.

## Shared state

`AppState` is handed to every handler:

| Field | Type | Why it can be shared between requests |
|---|---|---|
| `pool` | `SqlitePool` | internally reference-counted; hands out connections |
| `config` | `Arc<Config>` | read-only, so sharing is safe |
| `limiter` | `RateLimiter` | contains `Arc<Mutex<HashMap>>`: the mutex makes concurrent writes safe |

## Error handling

Every fallible function returns `Result<T, AppError>`. `AppError` implements axum's
`IntoResponse`, so `?` in a handler automatically becomes the right HTTP response.
Database details are logged on the server and never sent to the client.
