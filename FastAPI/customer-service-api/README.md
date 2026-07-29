# Customer Service API — FastAPI + SQLite learning project

This mirrors the structure of a Flask self-study project, but for FastAPI:
a sequence of small, runnable lessons that build up to one real project — a
customer service system storing customer records (personal data) and
support tickets.

## Setup

```bash
cd customer-service-api
python -m venv venv
source venv/bin/activate      # Windows: venv\Scripts\activate
pip install -r requirements.txt
```

## Part 1 — Lessons (`lessons/`)

Go through these in order. Each file is standalone and runnable on its own.

| File | What it teaches |
|---|---|
| `01_hello_fastapi.py` | First routes, path params, query params, auto docs at `/docs` |
| `02_pydantic_models.py` | Validating JSON bodies with Pydantic, `response_model` |
| `03_status_codes_errors.py` | `HTTPException`, status codes, clean error responses |
| `04_sqlite_basics.py` | Connecting to real SQLite, `Depends()` for DB connections |
| `05_sqlite_full_crud.py` | Full CRUD, Pydantic + SQLite together, a related tickets table |
| `06_auth_and_pii.py` | API key auth, masking personal data, public vs staff views |

Run any lesson with:

```bash
cd lessons
uvicorn 01_hello_fastapi:app --reload
```

Then open **http://127.0.0.1:8000/docs** — every lesson has a matching
"TRY THIS" section at the bottom of the file with specific things to click.

## Part 2 — The real project (`app/`)

Once you've been through the lessons, `app/` shows how the same ideas are
organized in an actual multi-file project instead of one big script:

```
app/
├── main.py          # FastAPI() instance, includes routers
├── database.py       # SQLAlchemy engine/session setup
├── models.py         # SQLAlchemy ORM tables (Customer, Ticket)
├── schemas.py         # Pydantic request/response models
├── security.py        # API key auth + phone-masking helper
└── routers/
    ├── customers.py
    └── tickets.py
```

Run it with:

```bash
# from the customer-service-api/ folder
uvicorn app.main:app --reload
```

Open **http://127.0.0.1:8000/docs**, click **Authorize**, and enter:

```
staff-secret-key-123
```

Then try the flow:

1. `POST /customers` — create a customer (staff only)
2. `GET /customers/{id}/public` — no auth needed, phone is masked, email is
   completely absent from the response shape
3. `GET /customers/{id}` — staff only, full record
4. `POST /customers/{id}/tickets` — open a support ticket
5. `PATCH /tickets/{id}` — update its status (try an invalid status value
   and watch it get rejected automatically)

## Why this structure

- **Lessons** = disposable, single-file, "learn one idea at a time" —
  same spirit as a Flask self-study repo.
- **`app/`** = how you'd actually structure this for a real codebase:
  routers instead of one giant file, an ORM instead of raw SQL, and a
  single `security.py` gate reused everywhere instead of copy-pasted checks.

## A note on the personal data angle

This project deliberately stores real PII (name, email, phone) so you
practice a pattern that matters in real customer service systems: **not
every caller should see the same shape of data**. The public endpoint
doesn't just hide the email in code — it uses an entirely different
Pydantic response model (`CustomerPublic`) that never declares the `email`
field at all, so it's structurally impossible for it to leak there, even
if the underlying query changes later.
