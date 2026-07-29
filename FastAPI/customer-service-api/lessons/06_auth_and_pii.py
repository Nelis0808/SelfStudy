"""
LESSON 6 — Protecting personal data: API keys + hiding sensitive fields
==========================================================================

Run with:
    uvicorn 06_auth_and_pii:app --reload

This project stores real personal data (name, email, phone). This lesson
adds two things every "customer service" style API needs:

  1. A simple API key check using FastAPI's Security/Depends system,
     so only requests with a valid key can read or write data.
  2. A pattern for exposing DIFFERENT levels of detail depending on
     who's asking (e.g. a "masked" phone number for a public-ish view
     vs the full record for an authenticated staff member).

This is a teaching example. For a production system you'd use hashed
API keys or OAuth2/JWT — see the note at the bottom.
"""

import sqlite3
from pathlib import Path

from fastapi import Depends, FastAPI, HTTPException, Security, status
from fastapi.security import APIKeyHeader
from pydantic import BaseModel, EmailStr, Field

DB_PATH = Path(__file__).parent / "lesson06.db"
app = FastAPI(title="Customer Service API - Lesson 6")

# In a real project this would come from an environment variable / secrets
# manager, never hardcoded. Kept simple here for learning purposes.
VALID_API_KEYS = {"staff-secret-key-123"}

api_key_header = APIKeyHeader(name="X-API-Key", auto_error=False)


def require_api_key(key: str | None = Security(api_key_header)):
    """
    A dependency that every protected route will use. FastAPI calls this
    BEFORE the route function runs. If it raises, the route body never
    executes at all — this is how you build a security gate once and
    reuse it everywhere, instead of copy-pasting an `if` check into
    every single route like you might in Flask.
    """
    if key is None or key not in VALID_API_KEYS:
        raise HTTPException(
            status_code=status.HTTP_401_UNAUTHORIZED,
            detail="Missing or invalid API key. Send it as header: X-API-Key",
        )
    return key


def init_db():
    conn = sqlite3.connect(DB_PATH)
    conn.execute(
        """
        CREATE TABLE IF NOT EXISTS customers (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            full_name TEXT NOT NULL,
            email TEXT NOT NULL UNIQUE,
            phone TEXT NOT NULL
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
    try:
        yield conn
    finally:
        conn.close()


class CustomerCreate(BaseModel):
    full_name: str = Field(min_length=2, max_length=100)
    email: EmailStr
    phone: str


# --- Public view: phone number is masked, this needs NO API key ---
class CustomerPublic(BaseModel):
    id: int
    full_name: str
    phone_masked: str


# --- Full view: everything, only for authenticated staff ---
class CustomerFull(BaseModel):
    id: int
    full_name: str
    email: EmailStr
    phone: str


def mask_phone(phone: str) -> str:
    """Keep only the last 2 digits visible: '0612345678' -> '********78'"""
    if len(phone) <= 2:
        return "*" * len(phone)
    return "*" * (len(phone) - 2) + phone[-2:]


# --- PUBLIC endpoint: no API key required, sensitive data is masked ---
@app.get("/public/customers/{customer_id}", response_model=CustomerPublic)
def get_customer_public(customer_id: int, db: sqlite3.Connection = Depends(get_db)):
    row = db.execute(
        "SELECT id, full_name, phone FROM customers WHERE id = ?", (customer_id,)
    ).fetchone()
    if row is None:
        raise HTTPException(status_code=404, detail="Customer not found")
    return {
        "id": row["id"],
        "full_name": row["full_name"],
        "phone_masked": mask_phone(row["phone"]),
    }


# --- STAFF endpoint: requires the API key, returns everything ---
# Notice `dependencies=[Depends(require_api_key)]` on the decorator itself.
# This runs the check without even injecting the key value into the function.
@app.get(
    "/staff/customers/{customer_id}",
    response_model=CustomerFull,
    dependencies=[Depends(require_api_key)],
)
def get_customer_full(customer_id: int, db: sqlite3.Connection = Depends(get_db)):
    row = db.execute(
        "SELECT id, full_name, email, phone FROM customers WHERE id = ?", (customer_id,)
    ).fetchone()
    if row is None:
        raise HTTPException(status_code=404, detail="Customer not found")
    return dict(row)


@app.post(
    "/staff/customers",
    response_model=CustomerFull,
    status_code=status.HTTP_201_CREATED,
    dependencies=[Depends(require_api_key)],
)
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


"""
TRY THIS:
1. In /docs, click the "Authorize" button (top right) and enter:
       staff-secret-key-123
   as the X-API-Key value. Now all "staff" endpoints will work from the
   docs UI.
2. POST a customer via /staff/customers (while authorized).
3. Log out of /docs (Authorize -> Logout) and try /staff/customers/{id}
   again -> 401 Unauthorized, body never runs.
4. GET /public/customers/{id} (no key needed) -> notice email is
   completely absent from the response (not just masked — the
   CustomerPublic model doesn't even declare that field, so it's
   physically impossible for it to leak here), and phone is masked.

WHY THIS MATTERS FOR REAL PII:
The response_model isn't just for prettifying output — it's a real
security boundary. Even if your database query (or a future bug)
accidentally includes extra sensitive columns, response_model strips
anything not explicitly declared on the output schema before it's
serialized to JSON.

FOR PRODUCTION, GO FURTHER:
  - Hash API keys / use OAuth2 with JWTs (see fastapi.security.OAuth2PasswordBearer)
  - Rate limit login attempts
  - Log access to sensitive records
  - Encrypt PII at rest, not just mask it in transit

NEXT: look at ../app/ for the same ideas assembled into one clean,
importable project structure (main.py, models.py, database.py, etc.)
instead of one big script per lesson.
"""
