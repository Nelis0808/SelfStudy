"""
db.py
-----
This module is the ONE place in the app that touches sqlite3 directly.
It shows the standard Flask <-> SQL integration pattern:

  * One connection per request, stored on Flask's `g` object, opened lazily
    and closed automatically via teardown_appcontext.
  * row_factory = sqlite3.Row so query results behave like dictionaries
    (row["email"]) instead of anonymous tuples (row[2]) - much easier to
    keep straight in templates.
  * PRAGMA foreign_keys = ON, because SQLite disables FK enforcement by
    default per-connection.
  * Every single query in this app uses '?' placeholders and passes values
    as a parameter tuple. That is the entire fix for SQL injection - see
    the /security page for a live demonstration of what happens without it.
"""

from __future__ import annotations

import os
import sqlite3
from collections.abc import Sequence
from flask import g

BASE_DIR = os.path.dirname(os.path.abspath(__file__))
DB_PATH = os.path.join(BASE_DIR, "data", "bank.db")


def get_db() -> sqlite3.Connection:
    """Return the request-scoped SQLite connection, opening it if needed."""
    if "db" not in g:
        g.db = sqlite3.connect(DB_PATH)
        g.db.row_factory = sqlite3.Row
        g.db.execute("PRAGMA foreign_keys = ON")
    return g.db


def close_db(exception: BaseException | None = None) -> None:
    """Close the request-scoped database connection."""
    db = g.pop("db", None)
    if db is not None:
        db.close()


def query_all(
    sql: str,
    params: Sequence[object] = (),
) -> list[sqlite3.Row]:
    """SELECT helper returning a list of sqlite3.Row objects."""
    return get_db().execute(sql, params).fetchall()


def query_one(
    sql: str,
    params: Sequence[object] = (),
) -> sqlite3.Row | None:
    """SELECT helper returning a single sqlite3.Row, or None."""
    return get_db().execute(sql, params).fetchone()


def execute(
    sql: str,
    params: Sequence[object] = (),
) -> int | None:
    """INSERT/UPDATE/DELETE helper. Commits and returns the new rowid."""
    db  = get_db()
    cur = db.execute(sql, params)
    db.commit()
    return cur.lastrowid


def log_action(
    employee_id: int | None,
    action: str,
    target_table: str,
    target_id: int | None,
    old_value: str | None = None,
    new_value: str | None = None,
    ip_address: str | None = None,
) -> None:
    """
    Write one row to audit_log. Used for events that the schema's own
    triggers do NOT cover automatically (logins, INSERTs, loan decisions,
    employee management) - the triggers in banking_schema.sql only fire on
    UPDATE/DELETE of accounts and transactions.
    """
    execute(
        """INSERT INTO audit_log
               (employee_id, action, target_table, target_id,
                old_value, new_value, ip_address)
           VALUES (?, ?, ?, ?, ?, ?, ?)""",
        (
            employee_id,
            action,
            target_table,
            target_id,
            old_value,
            new_value,
            ip_address,
        ),
    )