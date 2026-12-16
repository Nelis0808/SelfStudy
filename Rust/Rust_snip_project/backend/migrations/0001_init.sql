-- Initial schema. sqlx runs every file in this folder once, in filename order,
-- and remembers which ones it already applied (table `_sqlx_migrations`).
-- Never edit an applied migration; add a new file (0002_...) instead.

-- One row per short link.
CREATE TABLE links (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    -- The part after the slash: https://snip.example/<code>.
    -- UNIQUE makes the database itself refuse duplicates (race-condition safe).
    code       TEXT NOT NULL UNIQUE,
    target_url TEXT NOT NULL,
    -- SQLite stores dates as text. datetime('now') is UTC, "YYYY-MM-DD HH:MM:SS".
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

-- One row per visit to a short link. Many clicks belong to one link.
CREATE TABLE clicks (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    -- ON DELETE CASCADE: deleting a link also deletes its clicks.
    link_id    INTEGER NOT NULL REFERENCES links(id) ON DELETE CASCADE,
    clicked_at TEXT NOT NULL DEFAULT (datetime('now')),
    -- Optional: where the visitor came from. We deliberately do NOT store IP addresses.
    referrer   TEXT,
    user_agent TEXT
);

-- Stats queries always filter by link and time, so index exactly that.
CREATE INDEX idx_clicks_link_time ON clicks (link_id, clicked_at);
