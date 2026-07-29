"""
app.py
------
Meridian Trust - demo banking system.

This file wires Flask routes to the SQL database in data/bank.db. Every
query uses parameterized SQL ('?' placeholders + a tuple of values) - see
db.py's docstring and the /security page for why that specific habit is
the single most important line of defense a web app has against SQL
injection.

Run with:
    python data/seed_db.py     # once, to (re)build the database
    python app.py               # starts the dev server on :5000
"""

import os
import sqlite3
from datetime import datetime

from flask import (
    Flask, render_template, request, redirect, url_for,
    session, flash, abort, g
)
from werkzeug.security import check_password_hash

from db import get_db, close_db, query_all, query_one, execute, log_action, DB_PATH
from auth import (
    login_required, require_permission, current_employee, has_permission,
    get_csrf_token, csrf_protect, is_locked_out, recent_failed_logins,
    LOGIN_LOCKOUT_THRESHOLD, LOGIN_LOCKOUT_WINDOW_MIN,
)

app = Flask(__name__)

# In a real deployment this comes from an environment variable / secrets
# manager, never a source file. It signs the session cookie.
app.secret_key = os.environ.get("BANK_APP_SECRET_KEY", "dev-only-secret-change-me")

app.config.update(
    SESSION_COOKIE_HTTPONLY=True,   # JS on the page cannot read the cookie
    SESSION_COOKIE_SAMESITE="Lax",  # mitigates cross-site request forgery
)

app.teardown_appcontext(close_db)


@app.context_processor
def inject_globals():
    return {
        "current_employee": current_employee(),
        "has_permission": has_permission,
        "csrf_token": get_csrf_token if "employee_id" in session else (lambda: ""),
        "now": datetime.utcnow(),
    }


# ---------------------------------------------------------------------------
# Auth routes
# ---------------------------------------------------------------------------
@app.route("/")
def index():
    if "employee_id" in session:
        return redirect(url_for("dashboard"))
    return redirect(url_for("login"))


@app.route("/login", methods=["GET", "POST"])
def login():
    if "employee_id" in session:
        return redirect(url_for("dashboard"))

    if request.method == "POST":
        email = request.form.get("email", "").strip().lower()
        password = request.form.get("password", "")
        ip = request.remote_addr

        if is_locked_out(email):
            flash(
                f"Too many failed attempts for this account. "
                f"Try again in {LOGIN_LOCKOUT_WINDOW_MIN} minutes.",
                "danger",
            )
            log_action(None, "LOGIN_BLOCKED_LOCKOUT", "employees", 0,
                       new_value=email, ip_address=ip)
            return render_template("login.html")

        # Parameterized lookup - the email the user typed is treated purely
        # as data, never as part of the SQL text. Compare this to the
        # vulnerable version shown on the /security page.
        emp = query_one(
            "SELECT * FROM employees WHERE email = ? AND is_active = 1",
            (email,),
        )

        if emp and check_password_hash(emp["hashed_password"], password):
            session.clear()
            session["employee_id"] = emp["id"]
            session["role"] = emp["role"]
            session["full_name"] = emp["full_name"]
            get_csrf_token()
            log_action(emp["id"], "LOGIN_SUCCESS", "employees", emp["id"],
                       new_value=email, ip_address=ip)
            flash(f"Welcome back, {emp['full_name']}.", "success")
            nxt = request.args.get("next")
            return redirect(nxt or url_for("dashboard"))
        else:
            log_action(None, "LOGIN_FAILED", "employees", 0,
                       new_value=email, ip_address=ip)
            remaining = max(0, LOGIN_LOCKOUT_THRESHOLD - recent_failed_logins(email) - 1)
            flash("Invalid email or password.", "danger")
            if 0 < remaining <= 2:
                flash(f"Warning: {remaining} attempt(s) remaining before lockout.", "warning")

    return render_template("login.html")


@app.route("/logout")
def logout():
    emp_id = session.get("employee_id")
    if emp_id:
        log_action(emp_id, "LOGOUT", "employees", emp_id,
                   ip_address=request.remote_addr)
    session.clear()
    flash("You have been logged out.", "success")
    return redirect(url_for("login"))


# ---------------------------------------------------------------------------
# Dashboard
# ---------------------------------------------------------------------------
@app.route("/dashboard")
@login_required
def dashboard():
    role = session["role"]
    stats = {}
    stats["total_customers"] = query_one("SELECT COUNT(*) n FROM customers WHERE is_active = 1")["n"]
    stats["total_accounts"] = query_one("SELECT COUNT(*) n FROM accounts")["n"]
    stats["total_balance"] = query_one("SELECT COALESCE(SUM(balance),0) s FROM accounts WHERE status = 'active'")["s"]
    stats["pending_transactions"] = query_one("SELECT COUNT(*) n FROM transactions WHERE status = 'pending'")["n"]
    stats["pending_loans"] = query_one("SELECT COUNT(*) n FROM loans WHERE status = 'pending'")["n"]

    recent_transactions = query_all(
        """SELECT t.*, fa.account_number AS from_acc, ta.account_number AS to_acc
           FROM transactions t
           LEFT JOIN accounts fa ON fa.id = t.from_account_id
           LEFT JOIN accounts ta ON ta.id = t.to_account_id
           ORDER BY t.created_at DESC LIMIT 8"""
    )

    recent_activity = []
    if has_permission(role, "audit.view"):
        recent_activity = query_all(
            """SELECT al.*, e.full_name AS employee_name
               FROM audit_log al LEFT JOIN employees e ON e.id = al.employee_id
               ORDER BY al.timestamp DESC LIMIT 8"""
        )

    return render_template(
        "dashboard.html", stats=stats,
        recent_transactions=recent_transactions,
        recent_activity=recent_activity,
    )


# ---------------------------------------------------------------------------
# Customers
# ---------------------------------------------------------------------------
@app.route("/customers")
@require_permission("customer.view")
def customers():
    q = request.args.get("q", "").strip()
    if q:
        rows = query_all(
            """SELECT * FROM customers
               WHERE full_name LIKE ? OR email LIKE ?
               ORDER BY full_name""",
            (f"%{q}%", f"%{q}%"),
        )
    else:
        rows = query_all("SELECT * FROM customers ORDER BY full_name")
    return render_template("customers.html", customers=rows, q=q)


@app.route("/customers/<int:customer_id>")
@require_permission("customer.view")
def customer_detail(customer_id):
    customer = query_one("SELECT * FROM customers WHERE id = ?", (customer_id,))
    if not customer:
        abort(404)
    accounts = query_all("SELECT * FROM accounts WHERE customer_id = ?", (customer_id,))
    loans = query_all("SELECT * FROM loans WHERE customer_id = ?", (customer_id,))
    return render_template("customer_detail.html", customer=customer, accounts=accounts, loans=loans)


@app.route("/customers/<int:customer_id>/edit", methods=["POST"])
@require_permission("customer.edit")
@csrf_protect
def customer_edit(customer_id):
    customer = query_one("SELECT * FROM customers WHERE id = ?", (customer_id,))
    if not customer:
        abort(404)
    phone = request.form.get("phone", "").strip()
    address = request.form.get("address", "").strip()
    execute("UPDATE customers SET phone = ?, address = ? WHERE id = ?",
            (phone, address, customer_id))
    log_action(session["employee_id"], "UPDATE", "customers", customer_id,
               old_value=f"phone={customer['phone']}, address={customer['address']}",
               new_value=f"phone={phone}, address={address}",
               ip_address=request.remote_addr)
    flash("Customer contact details updated.", "success")
    return redirect(url_for("customer_detail", customer_id=customer_id))


# ---------------------------------------------------------------------------
# Accounts
# ---------------------------------------------------------------------------
@app.route("/accounts")
@require_permission("account.view")
def accounts():
    status_filter = request.args.get("status", "")
    if status_filter:
        rows = query_all(
            """SELECT a.*, c.full_name AS customer_name FROM accounts a
               JOIN customers c ON c.id = a.customer_id
               WHERE a.status = ? ORDER BY a.account_number""",
            (status_filter,),
        )
    else:
        rows = query_all(
            """SELECT a.*, c.full_name AS customer_name FROM accounts a
               JOIN customers c ON c.id = a.customer_id
               ORDER BY a.account_number"""
        )
    return render_template("accounts.html", accounts=rows, status_filter=status_filter)


@app.route("/accounts/<int:account_id>")
@require_permission("account.view")
def account_detail(account_id):
    account = query_one(
        """SELECT a.*, c.full_name AS customer_name, c.id AS customer_id
           FROM accounts a JOIN customers c ON c.id = a.customer_id
           WHERE a.id = ?""", (account_id,))
    if not account:
        abort(404)
    txns = query_all(
        """SELECT t.*, fa.account_number AS from_acc, ta.account_number AS to_acc
           FROM transactions t
           LEFT JOIN accounts fa ON fa.id = t.from_account_id
           LEFT JOIN accounts ta ON ta.id = t.to_account_id
           WHERE t.from_account_id = ? OR t.to_account_id = ?
           ORDER BY t.created_at DESC""",
        (account_id, account_id),
    )
    cards = query_all("SELECT * FROM cards WHERE account_id = ?", (account_id,))
    return render_template("account_detail.html", account=account, txns=txns, cards=cards)


@app.route("/accounts/<int:account_id>/status", methods=["POST"])
@require_permission("account.manage")
@csrf_protect
def account_status(account_id):
    account = query_one("SELECT * FROM accounts WHERE id = ?", (account_id,))
    if not account:
        abort(404)
    new_status = request.form.get("status")
    if new_status not in ("active", "frozen", "closed"):
        abort(400)
    execute("UPDATE accounts SET status = ? WHERE id = ?", (new_status, account_id))
    # Note: the trg_accounts_audit_update trigger in banking_schema.sql also
    # fires here automatically and writes its own audit_log row - this call
    # additionally records WHICH employee made the change, since the
    # trigger itself has no access to the Flask session.
    log_action(session["employee_id"], "STATUS_CHANGE", "accounts", account_id,
               old_value=account["status"], new_value=new_status,
               ip_address=request.remote_addr)
    flash(f"Account {account['account_number']} status changed to {new_status}.", "success")
    return redirect(url_for("account_detail", account_id=account_id))


# ---------------------------------------------------------------------------
# Transactions
# ---------------------------------------------------------------------------
@app.route("/transactions")
@require_permission("transaction.view")
def transactions():
    type_filter = request.args.get("type", "")
    sql = """SELECT t.*, fa.account_number AS from_acc, ta.account_number AS to_acc
              FROM transactions t
              LEFT JOIN accounts fa ON fa.id = t.from_account_id
              LEFT JOIN accounts ta ON ta.id = t.to_account_id"""
    params = ()
    if type_filter:
        sql += " WHERE t.transaction_type = ?"
        params = (type_filter,)
    sql += " ORDER BY t.created_at DESC LIMIT 200"
    rows = query_all(sql, params)
    return render_template("transactions.html", transactions=rows, type_filter=type_filter)


@app.route("/transactions/new", methods=["GET", "POST"])
@require_permission("transaction.create")
@csrf_protect
def transaction_new():
    all_accounts = query_all(
        """SELECT a.*, c.full_name AS customer_name FROM accounts a
           JOIN customers c ON c.id = a.customer_id
           WHERE a.status = 'active' ORDER BY a.account_number"""
    )

    if request.method == "POST":
        txn_type = request.form.get("transaction_type")
        amount_raw = request.form.get("amount", "")
        from_acc = request.form.get("from_account_id") or None
        to_acc = request.form.get("to_account_id") or None
        description = request.form.get("description", "").strip()

        try:
            amount = round(float(amount_raw), 2)
        except ValueError:
            flash("Amount must be a number.", "danger")
            return render_template("transaction_new.html", accounts=all_accounts)

        if amount <= 0:
            flash("Amount must be greater than zero.", "danger")
            return render_template("transaction_new.html", accounts=all_accounts)

        if txn_type == "deposit":
            from_acc = None
        elif txn_type == "withdrawal":
            to_acc = None
        elif txn_type == "transfer":
            if not from_acc or not to_acc:
                flash("Transfers require both a from-account and a to-account.", "danger")
                return render_template("transaction_new.html", accounts=all_accounts)
        else:
            abort(400)

        db = get_db()
        try:
            # A real transfer must be atomic: either both the debit and the
            # credit happen, or neither does. This is exactly what SQL
            # transactions (BEGIN / COMMIT / ROLLBACK) are for.
            db.execute("BEGIN")

            if from_acc:
                row = db.execute("SELECT balance, currency FROM accounts WHERE id = ?", (from_acc,)).fetchone()
                if row is None:
                    raise ValueError("Source account not found.")
                if row["balance"] < amount:
                    raise ValueError("Insufficient funds in source account.")
                db.execute(
                    "UPDATE accounts SET balance = balance - ? WHERE id = ?",
                    (amount, from_acc),
                )

            if to_acc:
                db.execute(
                    "UPDATE accounts SET balance = balance + ? WHERE id = ?",
                    (amount, to_acc),
                )

            ref_code = "TXN-" + datetime.utcnow().strftime("%y%m%d%H%M%S%f")[:12]
            cur = db.execute(
                """INSERT INTO transactions
                       (from_account_id, to_account_id, amount, transaction_type,
                        status, reference_code, description)
                   VALUES (?, ?, ?, ?, 'completed', ?, ?)""",
                (from_acc, to_acc, amount, txn_type, ref_code, description),
            )
            txn_id = cur.lastrowid

            db.execute(
                """INSERT INTO audit_log
                       (employee_id, action, target_table, target_id, new_value, ip_address)
                   VALUES (?, 'CREATE', 'transactions', ?, ?, ?)""",
                (session["employee_id"], txn_id,
                 f"type={txn_type}, amount={amount}, ref={ref_code}",
                 request.remote_addr),
            )

            db.commit()
            flash(f"Transaction {ref_code} completed successfully.", "success")
            return redirect(url_for("transactions"))

        except (ValueError, sqlite3.IntegrityError) as e:
            db.rollback()
            flash(f"Transaction failed and was rolled back: {e}", "danger")
            return render_template("transaction_new.html", accounts=all_accounts)

    return render_template("transaction_new.html", accounts=all_accounts)


# ---------------------------------------------------------------------------
# Loans
# ---------------------------------------------------------------------------
@app.route("/loans")
@require_permission("loan.view")
def loans():
    rows = query_all(
        """SELECT l.*, c.full_name AS customer_name, a.account_number,
                  e.full_name AS approved_by_name
           FROM loans l
           JOIN customers c ON c.id = l.customer_id
           JOIN accounts a ON a.id = l.account_id
           LEFT JOIN employees e ON e.id = l.approved_by_employee_id
           ORDER BY l.status = 'pending' DESC, l.id DESC"""
    )
    return render_template("loans.html", loans=rows)


@app.route("/loans/<int:loan_id>/decide", methods=["POST"])
@require_permission("loan.decide")
@csrf_protect
def loan_decide(loan_id):
    loan = query_one("SELECT * FROM loans WHERE id = ?", (loan_id,))
    if not loan:
        abort(404)
    decision = request.form.get("decision")
    if decision not in ("approved", "rejected"):
        abort(400)
    execute(
        """UPDATE loans SET status = ?, approved_at = DATETIME('now'),
                             approved_by_employee_id = ? WHERE id = ?""",
        (decision, session["employee_id"], loan_id),
    )
    log_action(session["employee_id"], "LOAN_DECISION", "loans", loan_id,
               old_value=loan["status"], new_value=decision,
               ip_address=request.remote_addr)
    flash(f"Loan #{loan_id} marked as {decision}.", "success")
    return redirect(url_for("loans"))


# ---------------------------------------------------------------------------
# Employees (admin only)
# ---------------------------------------------------------------------------
@app.route("/employees")
@require_permission("employee.manage")
def employees():
    rows = query_all("SELECT * FROM employees ORDER BY is_active DESC, full_name")
    return render_template("employees.html", employees=rows)


@app.route("/employees/<int:employee_id>/toggle", methods=["POST"])
@require_permission("employee.manage")
@csrf_protect
def employee_toggle(employee_id):
    emp = query_one("SELECT * FROM employees WHERE id = ?", (employee_id,))
    if not emp:
        abort(404)
    new_state = 0 if emp["is_active"] else 1
    execute("UPDATE employees SET is_active = ? WHERE id = ?", (new_state, employee_id))
    log_action(session["employee_id"], "EMPLOYEE_STATUS_CHANGE", "employees", employee_id,
               old_value=str(emp["is_active"]), new_value=str(new_state),
               ip_address=request.remote_addr)
    flash(f"{emp['full_name']} is now {'active' if new_state else 'deactivated'}.", "success")
    return redirect(url_for("employees"))


# ---------------------------------------------------------------------------
# Audit log (auditor / admin)
# ---------------------------------------------------------------------------
@app.route("/audit-log")
@require_permission("audit.view")
def audit_log_view():
    action_filter = request.args.get("action", "")
    sql = """SELECT al.*, e.full_name AS employee_name, e.role AS employee_role
              FROM audit_log al LEFT JOIN employees e ON e.id = al.employee_id"""
    params = ()
    if action_filter:
        sql += " WHERE al.action = ?"
        params = (action_filter,)
    sql += " ORDER BY al.timestamp DESC LIMIT 300"
    rows = query_all(sql, params)
    distinct_actions = query_all("SELECT DISTINCT action FROM audit_log ORDER BY action")
    return render_template("audit_log.html", logs=rows, action_filter=action_filter,
                            distinct_actions=distinct_actions)


# ---------------------------------------------------------------------------
# Security page + live SQL-injection demo
# ---------------------------------------------------------------------------
@app.route("/security")
@login_required
def security():
    return render_template("security.html", results=None, mode=None, query_shown=None)


@app.route("/security/injection-demo", methods=["POST"])
@login_required
@csrf_protect
def injection_demo():
    """
    A self-contained, READ-ONLY demonstration of SQL injection, run only
    against this app's own demo `customers` table.

    Two code paths, both real and both actually executed:

      'vulnerable' - builds the query with an f-string (user input becomes
                     part of the SQL text itself), AND additionally runs on
                     a connection opened in SQLite read-only URI mode, so
                     even a successful injection cannot modify data. This
                     mirrors the "least-privilege database account" defense
                     described on the SQL injection lesson page.

      'safe'       - the same search, but with a parameterized query. User
                     input is only ever bound as data.

    Try searching for:  x' OR '1'='1
    in the vulnerable box vs. the safe box to see the difference.
    """
    search_term = request.form.get("term", "")
    mode = request.form.get("mode")

    if mode == "vulnerable":
        query_shown = (
            "SELECT id, full_name, email, national_id FROM customers "
            f"WHERE full_name LIKE '%{search_term}%'"
        )
        # Opened read-only on purpose - defense in depth. Even though this
        # code is intentionally vulnerable, a real DROP TABLE / UPDATE
        # cannot succeed through this connection.
        ro_conn = sqlite3.connect(f"file:{DB_PATH}?mode=ro", uri=True)
        ro_conn.row_factory = sqlite3.Row
        try:
            results = ro_conn.execute(query_shown).fetchall()
            error = None
        except sqlite3.Error as e:
            results = []
            error = str(e)
        finally:
            ro_conn.close()
    elif mode == "safe":
        query_shown = "SELECT id, full_name, email, national_id FROM customers WHERE full_name LIKE ?"
        try:
            results = query_all(query_shown, (f"%{search_term}%",))
            error = None
        except sqlite3.Error as e:
            results = []
            error = str(e)
    else:
        abort(400)

    log_action(session["employee_id"], "SECURITY_DEMO_RUN", "customers", 0,
               new_value=f"mode={mode} term={search_term!r}",
               ip_address=request.remote_addr)

    return render_template("security.html", results=results, mode=mode,
                            query_shown=query_shown, search_term=search_term,
                            error=error)


# ---------------------------------------------------------------------------
# Error handlers
# ---------------------------------------------------------------------------
@app.errorhandler(403)
def forbidden(e):
    return render_template("403.html"), 403


@app.errorhandler(404)
def not_found(e):
    return render_template("404.html"), 404


if __name__ == "__main__":
    if not os.path.exists(DB_PATH):
        print("No database found - run `python data/seed_db.py` first.")
    app.run(debug=True, port=5000)
