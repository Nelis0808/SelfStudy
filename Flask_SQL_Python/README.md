# Meridian Trust — Demo Banking System

A fictional bank built with **Flask + raw SQL (SQLite)** to practice how the
two actually connect in a realistic, role-based, audited web application.
There is no real money, no real customers, and nothing here should be
reused as-is in production — but every mechanism (hashing, RBAC, CSRF,
transactions, audit logging, SQL injection) is a genuine, working example,
not a mockup.

## Quick start

```bash
pip install -r requirements.txt
python data/seed_db.py      # builds data/bank.db from banking_schema.sql
python app.py                # http://127.0.0.1:5000
```

### Demo logins

| Role    | Email                              | Password      |
|---------|-------------------------------------|---------------|
| Teller  | grace.mensah@bank.example.com       | teller123!    |
| Manager | david.kim@bank.example.com          | manager123!   |
| Auditor | thomas.weber@bank.example.com       | auditor123!   |
| Admin   | isabella.cruz@bank.example.com      | admin123!     |

Re-run `python data/seed_db.py` any time to reset to a clean demo state.

## Project layout

```
app.py                  Flask routes — the only file that decides *what* happens
auth.py                 RBAC permission matrix, login/permission decorators, CSRF, lockout
db.py                   The one module that talks sqlite3 directly (connection, helpers, audit_log writer)
data/banking_schema.sql Your original schema: tables, constraints, triggers, views, sample data
data/seed_db.py         Rebuilds bank.db from the schema and sets real password hashes
templates/              Jinja2 templates (one per page)
static/style.css        Stylesheet
```

## How Flask and SQL actually fit together here

This is the part worth studying closely, since it's what you asked to
learn:

1. **One connection per request.** `db.py` opens a `sqlite3.Connection` and
   stores it on Flask's request-scoped `g` object, then closes it in
   `teardown_appcontext`. You never manage connections in `app.py` — you
   just call `query_all(...)` / `query_one(...)` / `execute(...)`.

2. **`row_factory = sqlite3.Row`** makes query results behave like
   dictionaries (`row["email"]`) instead of positional tuples (`row[2]`),
   which is what makes `{{ customer.full_name }}` work directly in a
   template.

3. **Every value is a parameter, never a formatted string.**
   ```python
   query_one("SELECT * FROM employees WHERE email = ?", (email,))
   ```
   The `/security` page shows, live, what happens the moment you replace
   that `?` with an f-string.

4. **SQL transactions map onto business transactions.** `/transactions/new`
   wraps a transfer's debit and credit in `BEGIN` / `COMMIT` / `ROLLBACK` so
   a crash or an insufficient-funds check midway never leaves one account
   debited without the other being credited.

5. **Triggers vs. application code for audit logging.** `banking_schema.sql`
   already has triggers that fire on `UPDATE`/`DELETE` of `accounts` and
   `transactions`, independent of Flask. But triggers can't see *who* is
   logged in — so `app.py` additionally calls `log_action(...)` after
   sensitive operations to record the employee id and IP address alongside
   what the trigger already logged.

6. **The schema's role/permission comments become real code.** The
   `-- GRANT ...` statements documented in `banking_schema.sql` (for a real
   server database like PostgreSQL, since SQLite has no `GRANT`/`ROLE`
   system) are implemented in the app layer instead, as the
   `ROLE_PERMISSIONS` dict in `auth.py`. Same idea, different layer.

## Roles & permissions

| Permission             | Teller | Manager | Auditor | Admin |
|------------------------|:------:|:-------:|:-------:|:-----:|
| View customers         |    ✔   |   ✔    |    ✔    |   ✔  |
| Edit customer contact  |        |   ✔     |         |   ✔  |
| View accounts          |   ✔    |   ✔    |    ✔    |   ✔  |
| Freeze/close accounts  |        |   ✔     |         |   ✔  |
| View transactions      |   ✔    |   ✔    |    ✔    |   ✔  |
| Create transactions    |   ✔    |   ✔    |         |   ✔  |
| View loans             |        |   ✔     |    ✔   |   ✔  |
| Approve/reject loans   |        |   ✔     |        |   ✔  |
| View audit log         |        |         |     ✔  |   ✔  |
| Manage employees       |        |         |         |   ✔  |

National ID numbers on the customer detail page are additionally masked
for tellers regardless of the table above — a second, narrower layer of
restriction on top of RBAC, similar to how a real system might apply
column-level masking on top of table-level grants.

## Security page

`/security` documents every security mechanism actually running in this
app, and includes a **live** side-by-side SQL injection demo: the same
search box, run once as a naive f-string query and once as a parameterized
query, against the real `customers` table. The vulnerable path is
additionally sandboxed by opening its connection in SQLite's read-only URI
mode, so even a working injection can't modify data through it.

## What's deliberately left out

- No "add employee with password" form — see the note on `/employees` for
  why (avoiding a UI that invites typing plaintext passwords anywhere).
- No real GRANT/REVOKE — SQLite doesn't support per-connection database
  roles, so RBAC lives in the Flask layer instead (see `auth.py`). The
  original `banking_schema.sql` comments show what the equivalent
  PostgreSQL/MySQL statements would look like.
- No HTTPS/TLS — this is a local learning app; a real deployment would
  terminate TLS at a reverse proxy and set `SESSION_COOKIE_SECURE=True`.
