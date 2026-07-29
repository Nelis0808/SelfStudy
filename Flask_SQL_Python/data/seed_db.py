"""
seed_db.py
----------
Builds data/bank.db from banking_schema.sql (the schema + sample data you
already wrote while learning SQL), then replaces the placeholder password
hashes on the `employees` table with REAL hashes so you can actually log
into the Flask app.

Run this once before starting the app:

    python data/seed_db.py

It is safe to re-run: it drops and recreates every table via
banking_schema.sql (see the DROP TABLE IF EXISTS block at the top of that
file), so you always get back to a known, clean demo state.
"""

import sqlite3
import os
from werkzeug.security import generate_password_hash

BASE_DIR    = os.path.dirname(os.path.abspath(__file__))
SCHEMA_PATH = os.path.join(BASE_DIR, "banking_schema.sql")
DB_PATH     = os.path.join(BASE_DIR, "bank.db")

# Demo login credentials. In a real bank these would never be printed to a
# terminal or hardcoded anywhere - this exists purely so you have something
# to log in with while learning. See the /security page in the app for why
# this pattern (plaintext demo passwords in source) would be unacceptable
# in production.
DEMO_PASSWORDS = {
    "grace.mensah@bank.example.com" : "teller123!",
    "ngozi.adeyemi@bank.example.com": "teller123!",
    "david.kim@bank.example.com"    : "manager123!",
    "isabella.cruz@bank.example.com": "admin123!",
    "thomas.weber@bank.example.com" : "auditor123!",
}


def build_database():
    if os.path.exists(DB_PATH):
        os.remove(DB_PATH)

    with open(SCHEMA_PATH, "r") as f:
        schema_sql = f.read()

    conn = sqlite3.connect(DB_PATH)
    conn.executescript(schema_sql)
    conn.commit()

    # Replace placeholder hashes with real pbkdf2:sha256 hashes.
    cur = conn.cursor()
    for email, plaintext in DEMO_PASSWORDS.items():
        real_hash = generate_password_hash(plaintext)
        cur.execute(
            "UPDATE employees SET hashed_password = ? WHERE email = ?",
            (real_hash, email),
        )
    conn.commit()
    conn.close()
    print(f"Database built at {DB_PATH}")
    print("\nDemo credentials (email / password):")
    for email, plaintext in DEMO_PASSWORDS.items():
        print(f"  {email:<35}/ {plaintext:<12}/ {real_hash[:25]}...")


if __name__ == "__main__":
    build_database()
