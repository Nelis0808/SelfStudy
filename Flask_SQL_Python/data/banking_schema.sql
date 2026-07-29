-- ============================================================================
-- BANKING SCHEMA - Realistic SQLite bank database
-- Run with: sqlite3 bank.db
--           .read banking_schema.sql
-- ============================================================================
-- This file defines tables, constraints, triggers, views, sample data, and
-- documents role-based permissions. Security notes are included as comments
-- since SQLite itself has no built-in user/role/GRANT system (see
-- sql_29_roles_permissions.html on the learning site for full explanation).
-- ============================================================================

PRAGMA foreign_keys = ON;

-- ----------------------------------------------------------------------------
-- Clean slate (safe to re-run this script)
-- ----------------------------------------------------------------------------
DROP VIEW IF EXISTS transaction_report;
DROP VIEW IF EXISTS customer_summary;
DROP TRIGGER IF EXISTS trg_accounts_audit_update;
DROP TRIGGER IF EXISTS trg_accounts_audit_delete;
DROP TRIGGER IF EXISTS trg_transactions_audit_update;
DROP TRIGGER IF EXISTS trg_transactions_audit_delete;
DROP TABLE IF EXISTS audit_log;
DROP TABLE IF EXISTS loans;
DROP TABLE IF EXISTS cards;
DROP TABLE IF EXISTS transactions;
DROP TABLE IF EXISTS accounts;
DROP TABLE IF EXISTS employees;
DROP TABLE IF EXISTS customers;

-- ============================================================================
-- TABLE: customers
-- ============================================================================
CREATE TABLE customers (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    full_name       TEXT NOT NULL,
    email           TEXT NOT NULL UNIQUE,
    phone           TEXT,
    date_of_birth   TEXT NOT NULL,             -- ISO-8601: YYYY-MM-DD
    national_id     TEXT NOT NULL UNIQUE,      -- sensitive PII - restrict access via views/roles
    address         TEXT,
    created_at      TEXT NOT NULL    DEFAULT (DATETIME('now')),
    is_active       INTEGER NOT NULL DEFAULT 1 CHECK (is_active IN (0,1))
);

-- ============================================================================
-- TABLE: employees
-- Passwords are stored as HASHED values only.
-- NOTE: The hashes below are ILLUSTRATIVE PLACEHOLDERS for demo/teaching data.
-- Real systems must hash passwords with bcrypt, scrypt, or argon2 in the
-- APPLICATION LAYER before storage - SQL itself has no secure hashing function,
-- and a raw SQL HASH()/MD5() style function is NOT considered secure for passwords.
-- ============================================================================
CREATE TABLE employees (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    full_name       TEXT NOT NULL,
    role            TEXT NOT NULL CHECK (role IN ('teller','manager','admin','auditor')),
    email           TEXT NOT NULL UNIQUE,
    hashed_password TEXT NOT NULL,              -- placeholder hash strings only, see note above
    is_active       INTEGER NOT NULL DEFAULT 1 CHECK (is_active IN (0,1)),
    created_at      TEXT NOT NULL    DEFAULT (DATETIME('now'))
);

-- ============================================================================
-- TABLE: accounts
-- ============================================================================
CREATE TABLE accounts (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    customer_id     INTEGER NOT NULL,
    account_number  TEXT NOT NULL UNIQUE,
    account_type    TEXT NOT NULL CHECK (account_type IN ('checking','savings','loan')),
    balance         REAL NOT NULL DEFAULT 0 CHECK (balance >= 0),
    currency        TEXT NOT NULL DEFAULT 'USD',
    opened_at       TEXT NOT NULL DEFAULT (DATETIME('now')),
    status          TEXT NOT NULL DEFAULT 'active' CHECK (status IN ('active','frozen','closed')),
    FOREIGN KEY (customer_id) REFERENCES customers(id) ON DELETE RESTRICT
);

-- ============================================================================
-- TABLE: transactions
-- from_account_id / to_account_id are nullable to support external deposits
-- (money entering from outside the bank) and withdrawals (money leaving to
-- an ATM/cash), which have no corresponding internal counterpart account.
-- ============================================================================
CREATE TABLE transactions (
    id                INTEGER PRIMARY KEY AUTOINCREMENT,
    from_account_id   INTEGER,
    to_account_id     INTEGER,
    amount            REAL NOT NULL CHECK (amount > 0),
    currency          TEXT NOT NULL DEFAULT 'EUR',
    transaction_type  TEXT NOT NULL CHECK (transaction_type IN ('deposit','withdrawal','transfer','fee')),
    status            TEXT NOT NULL DEFAULT 'pending' CHECK (status IN ('pending','completed','failed','reversed')),
    reference_code    TEXT UNIQUE,
    description       TEXT,
    created_at        TEXT NOT NULL DEFAULT (DATETIME('now')),
    FOREIGN KEY (from_account_id) REFERENCES accounts(id) ON DELETE RESTRICT,
    FOREIGN KEY (to_account_id)   REFERENCES accounts(id) ON DELETE RESTRICT,
    CHECK (from_account_id IS NOT NULL OR to_account_id IS NOT NULL)
);

-- ============================================================================
-- TABLE: cards
-- Card numbers are NEVER stored in plaintext - only a one-way hash of the
-- full card number (e.g. SHA-256 applied at the application layer before
-- insert). What's stored here is a placeholder hash string for teaching
-- purposes. Real systems typically store only the last 4 digits in the
-- clear for display, plus a securely hashed/tokenized full number.
-- ============================================================================
CREATE TABLE cards (
    id               INTEGER PRIMARY KEY AUTOINCREMENT,
    account_id       INTEGER NOT NULL,
    card_number_hash TEXT NOT NULL UNIQUE,      -- hash only, never plaintext
    card_type        TEXT NOT NULL CHECK (card_type IN ('debit','credit')),
    expiry_date      TEXT NOT NULL,             -- YYYY-MM
    is_active        INTEGER NOT NULL DEFAULT 1    CHECK (is_active IN (0,1)),
    daily_limit      REAL    NOT NULL DEFAULT 1000 CHECK (daily_limit >= 0),
    FOREIGN KEY (account_id) REFERENCES accounts(id) ON DELETE RESTRICT
);

-- ============================================================================
-- TABLE: loans
-- ============================================================================
CREATE TABLE loans (
    id                INTEGER PRIMARY KEY AUTOINCREMENT,
    customer_id       INTEGER NOT NULL,
    account_id        INTEGER NOT NULL,
    principal_amount  REAL NOT NULL CHECK (principal_amount > 0),
    interest_rate     REAL NOT NULL CHECK (interest_rate >= 0),
    term_months       INTEGER NOT NULL CHECK (term_months > 0),
    status            TEXT NOT NULL DEFAULT 'pending'
                      CHECK (status IN ('pending','approved','rejected','closed','defaulted')),
    approved_at             TEXT,
    approved_by_employee_id INTEGER,
    FOREIGN KEY (customer_id)             REFERENCES customers(id) ON DELETE RESTRICT,
    FOREIGN KEY (account_id)              REFERENCES accounts(id)  ON DELETE RESTRICT,
    FOREIGN KEY (approved_by_employee_id) REFERENCES employees(id) ON DELETE RESTRICT
);

-- ============================================================================
-- TABLE: audit_log
-- Populated automatically by triggers below whenever accounts or
-- transactions are updated or deleted - never inserted into directly
-- by application code for those events.
-- ============================================================================
CREATE TABLE audit_log (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    employee_id  INTEGER,                        -- NULL if the system itself made the change
    action       TEXT NOT NULL,                  -- e.g. 'UPDATE', 'DELETE'
    target_table TEXT NOT NULL,
    target_id    INTEGER NOT NULL,
    old_value    TEXT,                           -- JSON-ish text snapshot of the changed field(s)
    new_value    TEXT,
    ip_address   TEXT,
    timestamp    TEXT NOT NULL DEFAULT (DATETIME('now')),
    FOREIGN KEY (employee_id) REFERENCES employees(id) ON DELETE RESTRICT
);

-- ============================================================================
-- INDEXES - speed up common lookups and joins
-- ============================================================================
CREATE INDEX idx_accounts_customer_id       ON accounts (customer_id);
CREATE INDEX idx_accounts_status            ON accounts (status);
CREATE INDEX idx_transactions_from_account  ON transactions (from_account_id);
CREATE INDEX idx_transactions_to_account    ON transactions (to_account_id);
CREATE INDEX idx_transactions_created_at    ON transactions (created_at);
CREATE INDEX idx_cards_account_id           ON cards (account_id);
CREATE INDEX idx_loans_customer_id          ON loans (customer_id);
CREATE INDEX idx_audit_log_target           ON audit_log (target_table, target_id);

-- ============================================================================
-- TRIGGERS - automatic audit logging
-- Any UPDATE or DELETE on accounts or transactions writes a row to audit_log.
-- employee_id is NULL here because these triggers fire regardless of which
-- application layer made the change; a real system would set the acting
-- employee_id via a session variable or pass it through the application layer.
-- ============================================================================

CREATE TRIGGER trg_accounts_audit_update
AFTER UPDATE ON accounts
FOR EACH ROW
BEGIN
    INSERT INTO audit_log (employee_id, action, target_table, target_id, old_value, new_value)
    VALUES (
        NULL, 'UPDATE', 'accounts', OLD.id,
        'balance=' || OLD.balance || ', status=' || OLD.status,
        'balance=' || NEW.balance || ', status=' || NEW.status
    );
END;

CREATE TRIGGER trg_accounts_audit_delete
AFTER DELETE ON accounts
FOR EACH ROW
BEGIN
    INSERT INTO audit_log (employee_id, action, target_table, target_id, old_value, new_value)
    VALUES (
        NULL, 'DELETE', 'accounts', OLD.id,
        'balance=' || OLD.balance || ', status=' || OLD.status,
        NULL
    );
END;

CREATE TRIGGER trg_transactions_audit_update
AFTER UPDATE ON transactions
FOR EACH ROW
BEGIN
    INSERT INTO audit_log (employee_id, action, target_table, target_id, old_value, new_value)
    VALUES (
        NULL, 'UPDATE', 'transactions', OLD.id,
        'amount=' || OLD.amount || ', status=' || OLD.status,
        'amount=' || NEW.amount || ', status=' || NEW.status
    );
END;

CREATE TRIGGER trg_transactions_audit_delete
AFTER DELETE ON transactions
FOR EACH ROW
BEGIN
    INSERT INTO audit_log (employee_id, action, target_table, target_id, old_value, new_value)
    VALUES (
        NULL, 'DELETE', 'transactions', OLD.id,
        'amount=' || OLD.amount || ', status=' || OLD.status,
        NULL
    );
END;

-- ============================================================================
-- VIEWS
-- ============================================================================

-- customer_summary: safe, read-only view for TELLER-level role.
-- Deliberately excludes national_id, address, and date_of_birth to limit
-- exposure of sensitive PII to front-line staff who don't need it.
CREATE VIEW customer_summary AS
SELECT
    c.id,
    c.full_name,
    c.email,
    c.is_active,
    COUNT(a.id)                 AS number_of_accounts,
    COALESCE(SUM(a.balance), 0) AS total_balance
FROM customers c
LEFT JOIN accounts a ON a.customer_id = c.id
GROUP BY c.id, c.full_name, c.email, c.is_active;

-- transaction_report: for AUDITOR-level role.
-- Joins account numbers in for readability without exposing card or customer PII.
CREATE VIEW transaction_report AS
SELECT
    t.id,
    t.amount,
    t.currency,
    t.transaction_type,
    t.status,
    t.reference_code,
    t.created_at,
    fa.account_number AS from_account_number,
    ta.account_number AS to_account_number
FROM transactions t
LEFT JOIN accounts fa ON fa.id = t.from_account_id
LEFT JOIN accounts ta ON ta.id = t.to_account_id;

-- ============================================================================
-- ROLES AND PERMISSIONS (documented as comments)
-- SQLite has no built-in GRANT/REVOKE system - these are the equivalent
-- standard-SQL statements you WOULD run on a server database such as
-- PostgreSQL or MySQL to enforce least-privilege access for this schema.
-- ============================================================================

-- CREATE ROLE teller;
-- CREATE ROLE manager;
-- CREATE ROLE admin;
-- CREATE ROLE auditor;
--
-- -- Tellers: day-to-day counter operations, restricted to safe views + inserts
-- GRANT SELECT ON customer_summary TO teller;
-- GRANT INSERT ON transactions TO teller;
-- GRANT SELECT ON accounts TO teller;
--
-- -- Managers: broader access, can approve loans, still no direct audit_log writes
-- GRANT SELECT, INSERT, UPDATE ON accounts TO manager;
-- GRANT SELECT, INSERT, UPDATE ON loans TO manager;
-- GRANT SELECT ON customer_summary TO manager;
--
-- -- Auditors: read-only, across audit-relevant views and the audit_log itself
-- GRANT SELECT ON transaction_report TO auditor;
-- GRANT SELECT ON audit_log TO auditor;
--
-- -- Admins: full schema control (still should not bypass audit triggers in practice)
-- GRANT ALL PRIVILEGES ON customers TO admin;
-- GRANT ALL PRIVILEGES ON accounts TO admin;
-- GRANT ALL PRIVILEGES ON employees TO admin;
--
-- -- Example of revoking a privilege that is no longer appropriate
-- REVOKE INSERT ON transactions FROM teller;

-- ============================================================================
-- SAMPLE DATA
-- ============================================================================

-- ---- customers (10) ----
INSERT INTO customers (full_name, email, phone, date_of_birth, national_id, address, is_active) VALUES
('Amara Osei',        'amara.osei@example.com',        '+233-20-555-0101', '1988-03-14', 'GH-NID-10001', '12 Liberation Rd, Accra',        1),
('Liam Chen',         'liam.chen@example.com',         '+1-415-555-0102',  '1992-07-22', 'US-SSN-10002', '445 Market St, San Francisco',   1),
('Sofia Rinaldi',     'sofia.rinaldi@example.com',     '+39-345-555-0103', '1990-04-12', 'IT-CF-10003',  'Via Roma 12, Milan',             1),
('Noah Andersen',     'noah.andersen@example.com',     '+45-20-555-0104',  '1985-11-03', 'DK-CPR-10004', 'Norrebrogade 8, Copenhagen',     1),
('Priya Sharma',      'priya.sharma@example.com',      '+91-98-5550-0105', '1995-01-27', 'IN-AAD-10005', 'MG Road 45, Bengaluru',          1),
('Carlos Mendoza',    'carlos.mendoza@example.com',    '+52-55-5550-0106', '1979-09-19', 'MX-CURP-10006','Av. Reforma 100, Mexico City',   1),
('Fatima Al-Sayed',   'fatima.alsayed@example.com',    '+971-50-555-0107', '1993-06-30', 'AE-EID-10007', 'Sheikh Zayed Rd, Dubai',         1),
('Emeka Nwosu',       'emeka.nwosu@example.com',       '+234-80-555-0108', '1982-12-08', 'NG-NIN-10008', '5 Awolowo Rd, Lagos',            1),
('Hana Kobayashi',    'hana.kobayashi@example.com',    '+81-90-5550-0109', '1997-02-16', 'JP-MYN-10009', '2-3-1 Shibuya, Tokyo',           1),
('Oliver Smith',      'oliver.smith@example.com',      '+44-20-7946-0110', '1989-08-25', 'UK-NINO-10010','21 Baker St, London',            0);

-- ---- employees (5) ----
-- hashed_password values are placeholder strings representing where a real
-- bcrypt/argon2 hash would go - NOT real hashes, NOT usable for authentication.
INSERT INTO employees (full_name, role, email, hashed_password, is_active) VALUES
('Grace Mensah',   'teller',  'grace.mensah@bank.example.com',   '$2b$12$placeholderHashValueTeller0001',  1),
('David Kim',      'manager', 'david.kim@bank.example.com',      '$2b$12$placeholderHashValueManager0002', 1),
('Isabella Cruz',  'admin',   'isabella.cruz@bank.example.com',  '$2b$12$placeholderHashValueAdmin00003',  1),
('Thomas Weber',   'auditor', 'thomas.weber@bank.example.com',   '$2b$12$placeholderHashValueAuditor0004', 1),
('Ngozi Adeyemi',  'teller',  'ngozi.adeyemi@bank.example.com',  '$2b$12$placeholderHashValueTeller0005',  1);

-- ---- accounts (15) ----
INSERT INTO accounts (customer_id, account_number, account_type, balance, currency, status) VALUES
(1,  'ACC-100001', 'checking', 3250.75,  'GHS', 'active'),
(1,  'ACC-100002', 'savings',  12000.00, 'GHS', 'active'),
(2,  'ACC-100003', 'checking', 5400.10,  'USD', 'active'),
(2,  'ACC-100004', 'savings',  22000.00, 'USD', 'active'),
(3,  'ACC-100005', 'checking', 875.40,   'EUR', 'active'),
(4,  'ACC-100006', 'savings',  9800.00,  'DKK', 'active'),
(4,  'ACC-100007', 'checking', 150.00,   'DKK', 'frozen'),
(5,  'ACC-100008', 'checking', 6200.00,  'INR', 'active'),
(5,  'ACC-100009', 'savings',  45000.00, 'INR', 'active'),
(6,  'ACC-100010', 'checking', 3000.00,  'MXN', 'active'),
(7,  'ACC-100011', 'checking', 18000.00, 'AED', 'active'),
(8,  'ACC-100012', 'savings',  4200.00,  'NGN', 'active'),
(9,  'ACC-100013', 'checking', 2750.00,  'JPY', 'active'),
(10, 'ACC-100014', 'checking', 0.00,     'GBP', 'closed'),
(3,  'ACC-100015', 'loan',     15000.00, 'EUR', 'active');

-- ---- transactions (40) ----
INSERT INTO transactions (from_account_id, to_account_id, amount, currency, transaction_type, status, reference_code, description, created_at) VALUES
(NULL, 1,  1000.00, 'GHS', 'deposit',    'completed', 'TXN-000001', 'Initial deposit',             '2026-01-05 09:12:00'),
(NULL, 2,  5000.00, 'GHS', 'deposit',    'completed', 'TXN-000002', 'Savings top-up',              '2026-01-06 10:00:00'),
(1, 2,      500.00, 'GHS', 'transfer',   'completed', 'TXN-000003', 'Move to savings',             '2026-01-07 11:30:00'),
(NULL, 3,  2500.00, 'USD', 'deposit',    'completed', 'TXN-000004', 'Paycheck deposit',            '2026-01-08 08:45:00'),
(3, NULL,   200.00, 'USD', 'withdrawal', 'completed', 'TXN-000005', 'ATM withdrawal',              '2026-01-08 18:20:00'),
(3, 4,     1000.00, 'USD', 'transfer',   'completed', 'TXN-000006', 'Move to savings',             '2026-01-09 09:00:00'),
(NULL, 4,  3000.00, 'USD', 'deposit',    'completed', 'TXN-000007', 'Bonus deposit',               '2026-01-10 14:15:00'),
(NULL, 5,   400.00, 'EUR', 'deposit',    'completed', 'TXN-000008', 'Cash deposit',                '2026-01-11 09:30:00'),
(5, NULL,    50.00, 'EUR', 'fee',        'completed', 'TXN-000009', 'Monthly maintenance fee',     '2026-01-12 00:05:00'),
(NULL, 6,  2000.00, 'DKK', 'deposit',    'completed', 'TXN-000010', 'Salary deposit',              '2026-01-13 08:00:00'),
(6, 7,      300.00, 'DKK', 'transfer',   'completed', 'TXN-000011', 'Transfer to checking',        '2026-01-14 12:00:00'),
(7, NULL,   100.00, 'DKK', 'withdrawal', 'failed',    'TXN-000012', 'ATM withdrawal - declined',   '2026-01-14 12:30:00'),
(NULL, 8,  1500.00, 'INR', 'deposit',    'completed', 'TXN-000013', 'Client payment',              '2026-01-15 10:10:00'),
(8, 9,     1000.00, 'INR', 'transfer',   'completed', 'TXN-000014', 'Move to savings',             '2026-01-15 10:40:00'),
(NULL, 9,  8000.00, 'INR', 'deposit',    'completed', 'TXN-000015', 'Investment payout',           '2026-01-16 09:00:00'),
(9, NULL,   500.00, 'INR', 'withdrawal', 'completed', 'TXN-000016', 'Cash withdrawal',             '2026-01-17 16:20:00'),
(NULL, 10, 1200.00, 'MXN', 'deposit',    'completed', 'TXN-000017', 'Freelance payment',           '2026-01-18 11:00:00'),
(10, NULL,  300.00, 'MXN', 'withdrawal', 'completed', 'TXN-000018', 'ATM withdrawal',              '2026-01-19 19:00:00'),
(NULL, 11, 9000.00, 'AED', 'deposit',    'completed', 'TXN-000019', 'Business income',             '2026-01-20 08:30:00'),
(11, NULL, 1200.00, 'AED', 'withdrawal', 'completed', 'TXN-000020', 'Rent withdrawal',             '2026-01-20 09:00:00'),
(NULL, 12, 2200.00, 'NGN', 'deposit',    'completed', 'TXN-000021', 'Savings contribution',        '2026-01-21 07:45:00'),
(12, NULL,   50.00, 'NGN', 'fee',        'completed', 'TXN-000022', 'Monthly fee',                 '2026-01-22 00:05:00'),
(NULL, 13, 1800.00, 'JPY', 'deposit',    'completed', 'TXN-000023', 'Salary deposit',              '2026-01-23 09:20:00'),
(13, NULL,  600.00, 'JPY', 'withdrawal', 'completed', 'TXN-000024', 'Cash withdrawal',             '2026-01-24 17:40:00'),
(1, 3,      150.00, 'GHS', 'transfer',   'completed', 'TXN-000025', 'International transfer',      '2026-01-25 10:00:00'),
(2, NULL,   700.00, 'GHS', 'withdrawal', 'completed', 'TXN-000026', 'Large cash withdrawal',       '2026-01-26 13:20:00'),
(NULL, 1,   900.00, 'GHS', 'deposit',    'pending',   'TXN-000027', 'Pending mobile deposit',      '2026-01-27 08:00:00'),
(4, NULL,  1500.00, 'USD', 'withdrawal', 'completed', 'TXN-000028', 'Wire transfer out',           '2026-01-27 09:15:00'),
(NULL, 6,   650.00, 'DKK', 'deposit',    'completed', 'TXN-000029', 'Refund',                      '2026-01-28 10:45:00'),
(9, 8,      400.00, 'INR', 'transfer',   'reversed',  'TXN-000030', 'Reversed erroneous transfer', '2026-01-28 15:00:00'),
(NULL, 14,  100.00, 'GBP', 'deposit',    'completed', 'TXN-000031', 'Final deposit before close',  '2026-01-29 09:00:00'),
(14, NULL,  100.00, 'GBP', 'withdrawal', 'completed', 'TXN-000032', 'Account closure withdrawal',  '2026-01-29 09:30:00'),
(NULL, 5,   220.00, 'EUR', 'deposit',    'completed', 'TXN-000033', 'Cash deposit',                '2026-01-30 11:00:00'),
(NULL, 11, 3000.00, 'AED', 'deposit',    'completed', 'TXN-000034', 'Client payment',              '2026-01-31 08:00:00'),
(11, 12,   500.00, 'AED', 'transfer',   'completed', 'TXN-000035', 'Cross-currency transfer',      '2026-02-01 09:00:00'),
(NULL, 2,  1000.00, 'GHS', 'deposit',    'completed', 'TXN-000036', 'Interest credit',             '2026-02-01 00:00:00'),
(NULL, 4,   500.00, 'USD', 'deposit',    'completed', 'TXN-000037', 'Interest credit',             '2026-02-01 00:00:00'),
(NULL, 9,   750.00, 'INR', 'deposit',    'completed', 'TXN-000038', 'Interest credit',             '2026-02-01 00:00:00'),
(3, NULL,    25.00, 'EUR', 'fee',        'completed', 'TXN-000039', 'Card replacement fee',        '2026-02-02 10:00:00'),
(NULL, 13,  300.00, 'JPY', 'deposit',    'completed', 'TXN-000040', 'Gift deposit',                '2026-02-03 12:00:00');

-- ---- cards (5) ----
-- card_number_hash values are placeholder hash strings (e.g. representing
-- SHA-256 of the full card number, computed at the application layer).
INSERT INTO cards (account_id, card_number_hash, card_type, expiry_date, is_active, daily_limit) VALUES
(1,  'hash_a1b2c3d4e5f6000000000000000000000000000000000001', 'debit',  '2028-06', 1, 1000.00),
(3,  'hash_a1b2c3d4e5f6000000000000000000000000000000000002', 'debit',  '2027-11', 1, 1500.00),
(5,  'hash_a1b2c3d4e5f6000000000000000000000000000000000003', 'credit', '2029-02', 1, 3000.00),
(8,  'hash_a1b2c3d4e5f6000000000000000000000000000000000004', 'debit',  '2028-09', 1, 2000.00),
(11, 'hash_a1b2c3d4e5f6000000000000000000000000000000000005', 'credit', '2027-05', 1, 5000.00);

-- ---- loans (3) ----
INSERT INTO loans (customer_id, account_id, principal_amount, interest_rate, term_months, status, approved_at, approved_by_employee_id) VALUES
(3, 15, 15000.00, 4.5, 36, 'approved', '2026-01-10 10:00:00', 2),
(6, 10, 8000.00,  6.2, 24, 'pending',  NULL,                  NULL),
(9, 13, 20000.00, 3.9, 60, 'approved', '2026-01-15 09:30:00', 3);

-- ============================================================================
-- End of banking_schema.sql
-- ============================================================================
