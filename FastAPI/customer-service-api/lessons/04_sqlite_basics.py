"""
LESSON 4 — Connecting FastAPI to a real SQLite database
==========================================================

Run with:
    uvicorn 04_sqlite_basics:app --reload

This lesson intentionally uses the raw `sqlite3` module (same one
you'd use in Flask) so you can see that FastAPI doesn't force any
particular database library on you — the same SQLite code from your
Flask project works here almost unchanged.

The FastAPI-specific piece introduced here is DEPENDENCY INJECTION via
`Depends()`. It's how FastAPI hands each request a fresh DB connection
and guarantees it gets closed afterwards, without you writing
try/finally in every single route.
"""

import sqlite3
from pathlib import Path

from fastapi import Depends, FastAPI, HTTPException

DB_PATH = Path(__file__).parent / "lesson04.db"

app = FastAPI(title="Customer Service API - Lesson 4")


def init_db():
    """Create the table if it doesn't exist yet. Called once at startup."""
    conn = sqlite3.connect(DB_PATH)
    conn.execute(
        """
        CREATE TABLE IF NOT EXISTS customers (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            full_name TEXT NOT NULL,
            email TEXT NOT NULL UNIQUE
        )
        """
    )
    conn.commit()
    conn.close()


# --- FastAPI's startup event: runs once when the server boots ---
# This replaces Flask's pattern of "just run a setup script before app.run()".
@app.on_event("startup")
def on_startup():
    init_db()


# --- The dependency ---
# Any route that adds `db: sqlite3.Connection = Depends(get_db)` to its
# parameters gets a fresh connection, and FastAPI guarantees `conn.close()`
# runs afterwards (even if the route raises an error), thanks to the
# try/finally + yield pattern below.
def get_db():
    conn = sqlite3.connect(DB_PATH)
    conn.row_factory = sqlite3.Row  # lets us access columns by name
    try:
        yield conn
    finally:
        conn.close()


@app.post("/customers", status_code=201)
def create_customer(full_name: str, email: str, db: sqlite3.Connection = Depends(get_db)):
    try:
        cursor = db.execute(
            "INSERT INTO customers (full_name, email) VALUES (?, ?)",
            (full_name, email),
        )
        db.commit()
        return {"id": cursor.lastrowid, "full_name": full_name, "email": email}
    except sqlite3.IntegrityError:
        raise HTTPException(status_code=409, detail="Email already exists")


@app.get("/customers")
def list_customers(db: sqlite3.Connection = Depends(get_db)):
    rows = db.execute("SELECT id, full_name, email FROM customers").fetchall()
    # sqlite3.Row objects aren't JSON-serializable directly, so convert to dicts
    return [dict(row) for row in rows]


@app.get("/customers/{customer_id}")
def get_customer(customer_id: int, db: sqlite3.Connection = Depends(get_db)):
    row = db.execute(
        "SELECT id, full_name, email FROM customers WHERE id = ?", (customer_id,)
    ).fetchone()
    if row is None:
        raise HTTPException(status_code=404, detail="Customer not found")
    return dict(row)


"""
TRY THIS:
1. Run the server — a lesson04.db SQLite file will appear next to this script.
2. Create a couple of customers via /docs.
3. Stop the server, restart it, and GET /customers again — the data
   persisted because it's a real file on disk, not the in-memory dict
   from Lesson 3.
4. Try creating a customer with a duplicate email -> clean 409 error,
   because SQLite's UNIQUE constraint raised IntegrityError and we
   translated it into an HTTP error ourselves.

NOTE: We used plain function arguments (full_name: str, email: str) as
query parameters here to keep focus on the Depends() pattern. In the
next lesson we go back to Pydantic request bodies AND SQLite together,
which is what a real project looks like.

NEXT: 05_sqlite_full_crud.py — the real thing: Pydantic models +
SQLite + full CRUD + a related "tickets" table.
"""
