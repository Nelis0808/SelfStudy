-- ============================================================================
-- BANKING QUERIES - 20 example queries, beginner to advanced
-- Run against a database already loaded with banking_schema.sql:
--   sqlite3 bank.db
--   .read banking_schema.sql
--   .read banking_queries.sql
-- ============================================================================


-- 1. BEGINNER: list all active customers
SELECT full_name, email
FROM customers
WHERE is_active = 1;


-- 2. BEGINNER: list all accounts with a balance over 5000, highest first
SELECT account_number, account_type, balance, currency
FROM accounts
WHERE balance > 5000
ORDER BY balance DESC;


-- 3. BEGINNER: count how many accounts exist per account type
SELECT account_type, COUNT(*) AS num_accounts
FROM accounts
GROUP BY account_type;


-- 4. BEGINNER: find all frozen or closed accounts
SELECT account_number, status
FROM accounts
WHERE status IN ('frozen', 'closed');


-- 5. BEGINNER: total balance held, grouped by currency
SELECT currency, SUM(balance) AS total_balance
FROM accounts
GROUP BY currency
ORDER BY total_balance DESC;


-- 6. INTERMEDIATE: each customer with their accounts (INNER JOIN)
SELECT c.full_name, a.account_number, a.account_type, a.balance
FROM customers c
JOIN accounts a ON a.customer_id = c.id
ORDER BY c.full_name;


-- 7. INTERMEDIATE: customers who have NO accounts at all (LEFT JOIN anti-pattern)
SELECT c.full_name
FROM customers c
LEFT JOIN accounts a ON a.customer_id = c.id
WHERE a.id IS NULL;


-- 8. INTERMEDIATE: total completed transaction volume per account, using COALESCE
--    to show 0 instead of NULL for accounts with no outgoing transactions
SELECT a.account_number, COALESCE(SUM(t.amount), 0) AS total_sent
FROM accounts a
LEFT JOIN transactions t ON t.from_account_id = a.id AND t.status = 'completed'
GROUP BY a.id, a.account_number
ORDER BY total_sent DESC;


-- 9. INTERMEDIATE: use CASE to bucket accounts into balance tiers
SELECT account_number, balance,
  CASE
    WHEN balance >= 20000 THEN 'high value'
    WHEN balance >= 2000  THEN 'standard'
    ELSE 'low balance'
  END AS balance_tier
FROM accounts
ORDER BY balance DESC;


-- 10. INTERMEDIATE: monthly transaction counts using date functions
SELECT STRFTIME('%Y-%m', created_at) AS month,
       COUNT(*)    AS transaction_count,
       SUM(amount) AS total_amount
FROM transactions
GROUP BY month
ORDER BY month;


-- 11. INTERMEDIATE: employees who have approved at least one loan (subquery with IN)
SELECT full_name, role
FROM employees
WHERE id IN 
    (
    SELECT approved_by_employee_id
    FROM loans
    WHERE approved_by_employee_id IS NOT NULL
    );


-- 12. INTERMEDIATE: accounts with an above-average balance (scalar subquery)
SELECT account_number, balance
FROM accounts
WHERE balance > (SELECT AVG(balance) FROM accounts)
ORDER BY balance DESC;


-- 13. ADVANCED: customers whose total balance across all accounts exceeds 10000
--     (aggregate + HAVING)
SELECT c.full_name, SUM(a.balance) AS total_balance
FROM customers c
JOIN accounts a ON a.customer_id = c.id
GROUP BY c.id, c.full_name
HAVING SUM(a.balance) > 10000
ORDER BY total_balance DESC;

SELECT c.full_name, SUM(a.balance) AS total_balance
FROM customers c
JOIN accounts a ON a.customer_id = c.id
WHERE SUM(a.balance) > 10000
GROUP BY c.id, c.full_name
ORDER BY total_balance DESC;


-- 14. ADVANCED: rank accounts by balance within their own account_type (window function)
SELECT account_number, account_type, balance,
       RANK() OVER (PARTITION BY account_type ORDER BY balance DESC) AS rank_in_type
FROM accounts
ORDER BY account_type, rank_in_type;


-- 15. ADVANCED: for each account, show the previous and next transaction amount
--     using LAG/LEAD (only counting transactions where this account is the sender)
SELECT from_account_id, id AS transaction_id, amount, created_at,
       LAG(amount)  OVER (PARTITION BY from_account_id ORDER BY created_at) AS prev_amount,
       LEAD(amount) OVER (PARTITION BY from_account_id ORDER BY created_at) AS next_amount
FROM transactions
WHERE from_account_id IS NOT NULL
ORDER BY from_account_id, created_at;


-- 16. ADVANCED: running balance-change total per account over time (window function)
SELECT from_account_id, created_at, amount,
       SUM(amount) OVER (
           PARTITION BY from_account_id
           ORDER BY created_at
           ROWS BETWEEN UNBOUNDED PRECEDING AND CURRENT ROW
       ) AS running_outflow
FROM transactions
WHERE from_account_id IS NOT NULL
ORDER BY from_account_id, created_at;


-- 17. ADVANCED: top 2 largest completed transactions PER account (CTE + window function)
WITH ranked_transactions AS (
    SELECT id, from_account_id, amount, created_at,
           ROW_NUMBER() OVER (
               PARTITION BY from_account_id ORDER BY amount DESC
           ) AS rn
    FROM transactions
    WHERE status = 'completed' AND from_account_id IS NOT NULL
)
SELECT from_account_id, id AS transaction_id, amount, created_at
FROM ranked_transactions
WHERE rn <= 2
ORDER BY from_account_id, amount DESC;


-- 18. ADVANCED: full customer financial picture using multiple CTEs
--     (total balance, total transactions sent, and loan exposure combined)
WITH balances AS (
    SELECT customer_id, SUM(balance) AS total_balance
    FROM accounts
    GROUP BY customer_id
),
outgoing AS (
    SELECT a.customer_id, COALESCE(SUM(t.amount), 0) AS total_sent
    FROM accounts a
    LEFT JOIN transactions t
           ON t.from_account_id = a.id AND t.status = 'completed'
    GROUP BY a.customer_id
),
loan_exposure AS (
    SELECT customer_id, COALESCE(SUM(principal_amount), 0) AS total_loans
    FROM loans
    WHERE status = 'approved'
    GROUP BY customer_id
)
SELECT c.full_name,
       COALESCE(b.total_balance, 0)  AS total_balance,
       COALESCE(o.total_sent, 0)     AS total_sent,
       COALESCE(l.total_loans, 0)    AS total_loans
FROM customers c
LEFT JOIN balances b       ON b.customer_id = c.id
LEFT JOIN outgoing o       ON o.customer_id = c.id
LEFT JOIN loan_exposure l  ON l.customer_id = c.id
ORDER BY total_balance DESC;


-- 19. ADVANCED: detect potentially suspicious rapid transactions - more than one
--     completed transaction from the same account within a 60-minute window
--     (correlated subquery)
SELECT t1.from_account_id, t1.id AS transaction_id, t1.amount, t1.created_at
FROM transactions t1
WHERE t1.status = 'completed'
  AND t1.from_account_id IS NOT NULL
  AND EXISTS (
      SELECT 1 FROM transactions t2
      WHERE t2.from_account_id = t1.from_account_id
        AND t2.id != t1.id
        AND t2.status = 'completed'
        AND ABS(JULIANDAY(t2.created_at) - JULIANDAY(t1.created_at)) * 24 * 60 <= 60
  )
ORDER BY t1.from_account_id, t1.created_at;


-- 20. ADVANCED: full audit trail joined back to readable account numbers,
--     using the transaction_report view plus a UNION ALL to also surface
--     account-level audit_log entries in one combined report
SELECT 'transaction' AS source, tr.id, tr.transaction_type AS detail,
       tr.amount, tr.status, tr.created_at
FROM transaction_report tr
WHERE tr.status IN ('reversed', 'failed')

UNION ALL

SELECT 'audit_log' AS source, al.id, al.action AS detail,
       NULL AS amount, al.target_table AS status, al.timestamp AS created_at
FROM audit_log al
WHERE al.target_table = 'accounts'

ORDER BY created_at DESC;

-- ============================================================================
-- End of banking_queries.sql
-- ============================================================================
