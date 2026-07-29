"""
LESSON 5 — Full CRUD: Pydantic models + SQLite + related tables
===================================================================

Run with:
    uvicorn 05_sqlite_full_crud:app --reload

This combines everything so far:
    - Pydantic models for validation (Lesson 2)
    - HTTPException for clean errors (Lesson 3)
    - SQLite via Depends() (Lesson 4)

...and adds a second table (support tickets) linked to customers via a
foreign key, so you get practice with a realistic one-to-many relationship.
"""

import sqlite3
from datetime import datetime
from enum import Enum
from pathlib import Path

from fastapi import Depends, FastAPI, HTTPException, status
from pydantic import BaseModel, EmailStr, Field

DB_PATH = Path(__file__).parent / "lesson05.db"
app = FastAPI(title="Customer Service API - Lesson 5")


# ---------- Database setup ----------
def init_db():
    conn = sqlite3.connect(DB_PATH)
    conn.execute(
        """
        CREATE TABLE IF NOT EXISTS customers (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            full_name TEXT NOT NULL,
            email TEXT NOT NULL UNIQUE,
            phone TEXT
        )
        """
    )
    conn.execute(
        """
        CREATE TABLE IF NOT EXISTS tickets (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            customer_id INTEGER NOT NULL,
            subject TEXT NOT NULL,
            status TEXT NOT NULL DEFAULT 'open',
            created_at TEXT NOT NULL,
            FOREIGN KEY (customer_id) REFERENCES customers (id)
        )
        """
    )
    conn.commit()
    conn.close()


@app.on_event("startup")
def on_startup():
    init_db()


def get_db():
    conn = sqlite3.connect(DB_PATH)
    conn.row_factory = sqlite3.Row
    conn.execute("PRAGMA foreign_keys = ON")
    try:
        yield conn
    finally:
        conn.close()


# ---------- Pydantic models ----------
class TicketStatus(str, Enum):
    """An Enum as a Pydantic type -> the docs render this as a dropdown,
    and any other value is rejected automatically."""
    open = "open"
    in_progress = "in_progress"
    closed = "closed"


class CustomerCreate(BaseModel):
    full_name: str = Field(min_length=2, max_length=100)
    email: EmailStr
    phone: str | None = None


class CustomerOut(BaseModel):
    id: int
    full_name: str
    email: EmailStr
    phone: str | None


class TicketCreate(BaseModel):
    subject: str = Field(min_length=3, max_length=200)


class TicketOut(BaseModel):
    id: int
    customer_id: int
    subject: str
    status: TicketStatus
    created_at: str


class TicketUpdate(BaseModel):
    status: TicketStatus


# ---------- Customer endpoints ----------
@app.post("/customers", response_model=CustomerOut, status_code=status.HTTP_201_CREATED)
def create_customer(customer: CustomerCreate, db: sqlite3.Connection = Depends(get_db)):
    try:
        cursor = db.execute(
            "INSERT INTO customers (full_name, email, phone) VALUES (?, ?, ?)",
            (customer.full_name, customer.email, customer.phone),
        )
        db.commit()
    except sqlite3.IntegrityError:
        raise HTTPException(status_code=409, detail="Email already exists")
    return {"id": cursor.lastrowid, **customer.model_dump()}


@app.get("/customers", response_model=list[CustomerOut])
def list_customers(db: sqlite3.Connection = Depends(get_db)):
    rows = db.execute("SELECT id, full_name, email, phone FROM customers").fetchall()
    return [dict(row) for row in rows]


@app.get("/customers/{customer_id}", response_model=CustomerOut)
def get_customer(customer_id: int, db: sqlite3.Connection = Depends(get_db)):
    row = db.execute(
        "SELECT id, full_name, email, phone FROM customers WHERE id = ?", (customer_id,)
    ).fetchone()
    if row is None:
        raise HTTPException(status_code=404, detail="Customer not found")
    return dict(row)


@app.delete("/customers/{customer_id}", status_code=status.HTTP_204_NO_CONTENT)
def delete_customer(customer_id: int, db: sqlite3.Connection = Depends(get_db)):
    result = db.execute("DELETE FROM customers WHERE id = ?", (customer_id,))
    db.commit()
    if result.rowcount == 0:
        raise HTTPException(status_code=404, detail="Customer not found")
    return None


# ---------- Ticket endpoints (nested under a customer) ----------
def _get_customer_or_404(customer_id: int, db: sqlite3.Connection):
    row = db.execute("SELECT id FROM customers WHERE id = ?", (customer_id,)).fetchone()
    if row is None:
        raise HTTPException(status_code=404, detail="Customer not found")


@app.post(
    "/customers/{customer_id}/tickets",
    response_model=TicketOut,
    status_code=status.HTTP_201_CREATED,
)
def create_ticket(
    customer_id: int, ticket: TicketCreate, db: sqlite3.Connection = Depends(get_db)
):
    _get_customer_or_404(customer_id, db)
    created_at = datetime.utcnow().isoformat()
    cursor = db.execute(
        "INSERT INTO tickets (customer_id, subject, status, created_at) VALUES (?, ?, 'open', ?)",
        (customer_id, ticket.subject, created_at),
    )
    db.commit()
    return {
        "id": cursor.lastrowid,
        "customer_id": customer_id,
        "subject": ticket.subject,
        "status": "open",
        "created_at": created_at,
    }


@app.get("/customers/{customer_id}/tickets", response_model=list[TicketOut])
def list_tickets_for_customer(customer_id: int, db: sqlite3.Connection = Depends(get_db)):
    _get_customer_or_404(customer_id, db)
    rows = db.execute(
        "SELECT * FROM tickets WHERE customer_id = ? ORDER BY created_at DESC", (customer_id,)
    ).fetchall()
    return [dict(row) for row in rows]


@app.patch("/tickets/{ticket_id}", response_model=TicketOut)
def update_ticket_status(
    ticket_id: int, update: TicketUpdate, db: sqlite3.Connection = Depends(get_db)
):
    result = db.execute(
        "UPDATE tickets SET status = ? WHERE id = ?", (update.status.value, ticket_id)
    )
    db.commit()
    if result.rowcount == 0:
        raise HTTPException(status_code=404, detail="Ticket not found")
    row = db.execute("SELECT * FROM tickets WHERE id = ?", (ticket_id,)).fetchone()
    return dict(row)


"""
TRY THIS:
1. Create a customer, then create 2-3 tickets under /customers/{id}/tickets
2. GET /customers/{id}/tickets and see them all
3. PATCH /tickets/{id} with {"status": "closed"} — try sending
   {"status": "banana"} instead and see the Enum reject it automatically
4. Try deleting a customer that has tickets — notice SQLite's foreign key
   won't stop this by default in this simple schema (a good exercise:
   add ON DELETE CASCADE or a manual check before delete)

NEXT: 06_auth_and_pii.py — this project stores personal data (name,
email, phone). Let's add basic protection: API key auth + hiding
sensitive fields from unauthorized responses.
"""
