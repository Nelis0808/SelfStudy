"""
auth.py
-------
Authentication and authorization for the demo bank.

Design notes (this is the "professional" part of the app):

  * Sessions, not tokens. Flask's session cookie is signed (not encrypted)
    with app.secret_key, so we only ever put an employee id + role in it,
    never a password or anything sensitive.
  * Passwords are checked with werkzeug.security.check_password_hash
    (pbkdf2:sha256 with a per-password salt). Nothing in this codebase ever
    compares a plaintext password to a stored value.
  * Role-Based Access Control (RBAC): each employee has exactly one role
    (teller / manager / auditor / admin, enforced by a CHECK constraint in
    the schema). Roles map to a set of fine-grained PERMISSIONS below, and
    routes are protected by permission, not by role name directly - this
    is the same pattern real systems use so you can regrant/rename roles
    later without touching route code.
  * CSRF protection: a random token is generated at login and stored in the
    session; every state-changing form embeds it as a hidden field, and
    every POST route checks it via @csrf_protect before doing anything.
  * Basic brute-force protection: failed logins are counted from audit_log
    itself (see LOGIN_FAILED entries) - if an email has 5+ failed attempts
    in the last 15 minutes, further attempts are refused even with the
    correct password, and this is logged too.
"""

from __future__ import annotations

import secrets
from collections.abc import Callable
from functools import wraps
from typing import Any

from flask import abort, flash, redirect, request, session, url_for
from sqlite3 import Row

from db import log_action, query_one

# ---------------------------------------------------------------------------
# Role -> permissions matrix
# ---------------------------------------------------------------------------
ROLE_PERMISSIONS: dict[str, set[str]] = {
    "teller": {
        "customer.view",
        "account.view",
        "transaction.view",
        "transaction.create",
    },
    "manager": {
        "customer.view",
        "customer.edit",
        "account.view",
        "account.manage",   # freeze / unfreeze / close
        "transaction.view",
        "transaction.create",
        "loan.view",
        "loan.decide",      # approve / reject
    },
    "auditor": {
        "customer.view",
        "account.view",
        "transaction.view",
        "loan.view",
        "audit.view",
    },
    "admin": {"*"},         # wildcard: every permission
}

LOGIN_LOCKOUT_THRESHOLD : int = 5
LOGIN_LOCKOUT_WINDOW_MIN: int = 15


def has_permission(role: str | None, permission: str) -> bool:
    granted = ROLE_PERMISSIONS.get(role or "", set())
    return "*" in granted or permission in granted


def current_employee() -> Row | None:
    """Return the logged-in employee's DB row, or None."""
    emp_id = session.get("employee_id")
    if emp_id is None:
        return None
    return query_one("SELECT * FROM employees WHERE id = ?", (emp_id,))


def login_required(view: Callable[..., Any]) -> Callable[..., Any]:
    @wraps(view)
    def wrapped(*args: Any, **kwargs: Any) -> Any:
        if "employee_id" not in session:
            flash("Please log in to continue.", "warning")
            return redirect(url_for("login", next=request.path))
        return view(*args, **kwargs)

    return wrapped


def require_permission(permission: str) -> Callable[[Callable[..., Any]], Callable[..., Any]]:
    """Route decorator: 403s if the logged-in employee's role lacks it."""

    def decorator(view: Callable[..., Any]) -> Callable[..., Any]:
        @wraps(view)
        @login_required
        def wrapped(*args: Any, **kwargs: Any) -> Any:
            role = session.get("role")
            if not has_permission(role, permission):
                log_action(
                    session.get("employee_id"),
                    "ACCESS_DENIED",
                    "route",
                    0,
                    new_value=f"permission={permission} path={request.path}",
                    ip_address=request.remote_addr,
                )
                abort(403)
            return view(*args, **kwargs)

        return wrapped

    return decorator


# ---------------------------------------------------------------------------
# CSRF protection: enforce actions by humans, not other applications
# ---------------------------------------------------------------------------
def get_csrf_token() -> str:
    if "csrf_token" not in session:
        session["csrf_token"] = secrets.token_hex(32)
    return session["csrf_token"]


def csrf_protect(view: Callable[..., Any]) -> Callable[..., Any]:
    @wraps(view)
    def wrapped(*args: Any, **kwargs: Any) -> Any:
        if request.method == "POST":
            form_token    = request.form.get("csrf_token", "")
            session_token = session.get("csrf_token", "")
            if not form_token or not secrets.compare_digest(form_token, session_token):
                abort(400, description="Invalid or missing CSRF token.")
        return view(*args, **kwargs)

    return wrapped


# ---------------------------------------------------------------------------
# Brute-force lockout check (SQL-driven)
# ---------------------------------------------------------------------------
def recent_failed_logins(email: str) -> int:
    row = query_one(
        """SELECT COUNT(*) AS n FROM audit_log
           WHERE action = 'LOGIN_FAILED'
             AND new_value = ?
             AND timestamp >= DATETIME('now', ?)""",
        (email, f"-{LOGIN_LOCKOUT_WINDOW_MIN} minutes"),
    )
    return row["n"] if row else 0


def is_locked_out(email: str) -> bool:
    return recent_failed_logins(email) >= LOGIN_LOCKOUT_THRESHOLD