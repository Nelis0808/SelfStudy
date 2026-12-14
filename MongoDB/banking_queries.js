// ============================================================================
// BANKING QUERIES - 20 example queries, beginner to advanced
// The MongoDB twin of ../SQL/banking_queries.sql: same 20 questions, same order.
// Every query shows the original SQL in a comment, so you can compare line by line.
//
// Run against a database already loaded with banking_seed.js:
//   mongosh "mongodb://localhost:27017/bank" --file banking_queries.js
// or, inside mongosh:
//   use bank
//   load('banking_queries.js')
// ============================================================================

// Small helper: print a title and every returned document (works for cursors and arrays).
function show(label, result) {
  print('\n-- ' + label);
  var docs = result && typeof result.toArray === 'function' ? result.toArray() : [].concat(result);
  docs.forEach(function (d) { printjson(d); });
}


// 1. BEGINNER: list all active customers
//    SQL: SELECT full_name, email FROM customers WHERE is_active = 1;
show('1. active customers',
  db.customers.find({ isActive: true }, { _id: 0, fullName: 1, email: 1 }));


// 2. BEGINNER: list all accounts with a balance over 5000, highest first
//    SQL: SELECT account_number, account_type, balance, currency FROM accounts
//         WHERE balance > 5000 ORDER BY balance DESC;
show('2. accounts over 5000',
  db.accounts.find(
    { balance: { $gt: 5000 } },
    { _id: 0, accountNumber: 1, accountType: 1, balance: 1, currency: 1 }
  ).sort({ balance: -1 }));


// 3. BEGINNER: count how many accounts exist per account type
//    SQL: SELECT account_type, COUNT(*) AS num_accounts FROM accounts GROUP BY account_type;
show('3. accounts per type',
  db.accounts.aggregate([
    { $group: { _id: '$accountType', numAccounts: { $sum: 1 } } },
    { $sort: { _id: 1 } }
  ]));


// 4. BEGINNER: find all frozen or closed accounts
//    SQL: SELECT account_number, status FROM accounts WHERE status IN ('frozen', 'closed');
show('4. frozen or closed accounts',
  db.accounts.find({ status: { $in: ['frozen', 'closed'] } }, { _id: 0, accountNumber: 1, status: 1 }));


// 5. BEGINNER: total balance held, grouped by currency
//    SQL: SELECT currency, SUM(balance) AS total_balance FROM accounts
//         GROUP BY currency ORDER BY total_balance DESC;
show('5. total balance per currency',
  db.accounts.aggregate([
    { $group: { _id: '$currency', totalBalance: { $sum: '$balance' } } },
    { $sort: { totalBalance: -1 } }
  ]));


// 6. INTERMEDIATE: each customer with their accounts (INNER JOIN)
//    SQL: SELECT c.full_name, a.account_number, a.account_type, a.balance
//         FROM customers c JOIN accounts a ON a.customer_id = c.id ORDER BY c.full_name;
//    $lookup is a LEFT join; $unwind drops customers with an empty array => INNER join.
show('6. customers with their accounts',
  db.customers.aggregate([
    { $lookup: { from: 'accounts', localField: '_id', foreignField: 'customerId', as: 'account' } },
    { $unwind: '$account' },
    { $project: { _id: 0, fullName: 1, accountNumber: '$account.accountNumber',
                  accountType: '$account.accountType', balance: '$account.balance' } },
    { $sort: { fullName: 1, accountNumber: 1 } }
  ]));


// 7. INTERMEDIATE: customers who have NO accounts at all (LEFT JOIN anti-pattern)
//    SQL: SELECT c.full_name FROM customers c
//         LEFT JOIN accounts a ON a.customer_id = c.id WHERE a.id IS NULL;
show('7. customers without accounts',
  db.customers.aggregate([
    { $lookup: { from: 'accounts', localField: '_id', foreignField: 'customerId', as: 'accts' } },
    { $match: { accts: { $size: 0 } } },
    { $project: { _id: 0, fullName: 1 } }
  ]));


// 8. INTERMEDIATE: total completed outgoing volume per account; accounts that never sent
//    anything show 0 (SQL: COALESCE). Uses the pipeline form of $lookup (join + extra filter).
//    SQL: SELECT a.account_number, COALESCE(SUM(t.amount), 0) AS total_sent
//         FROM accounts a
//         LEFT JOIN transactions t ON t.from_account_id = a.id AND t.status = 'completed'
//         GROUP BY a.id, a.account_number ORDER BY total_sent DESC;
show('8. total sent per account',
  db.accounts.aggregate([
    { $lookup: {
        from: 'transactions',
        let: { accId: '$_id' },
        pipeline: [ { $match: { status: 'completed', $expr: { $eq: ['$fromAccountId', '$$accId'] } } } ],
        as: 'sent'
    } },
    { $project: { _id: 0, accountNumber: 1, totalSent: { $sum: '$sent.amount' } } },   // $sum of [] is 0
    { $sort: { totalSent: -1, accountNumber: 1 } }
  ]));


// 9. INTERMEDIATE: bucket accounts into balance tiers (SQL: CASE -> MongoDB: $switch)
//    SQL: SELECT account_number, balance, CASE WHEN balance >= 20000 THEN 'high value'
//         WHEN balance >= 2000 THEN 'standard' ELSE 'low balance' END AS balance_tier
//         FROM accounts ORDER BY balance DESC;
show('9. balance tiers',
  db.accounts.aggregate([
    { $project: { _id: 0, accountNumber: 1, balance: 1,
        balanceTier: { $switch: {
          branches: [
            { case: { $gte: ['$balance', 20000] }, then: 'high value' },
            { case: { $gte: ['$balance', 2000] },  then: 'standard' }
          ],
          default: 'low balance'
        } } } },
    { $sort: { balance: -1 } }
  ]));


// 10. INTERMEDIATE: monthly transaction counts using date operators
//     SQL: SELECT STRFTIME('%Y-%m', created_at) AS month, COUNT(*), SUM(amount)
//          FROM transactions GROUP BY month ORDER BY month;
show('10. transactions per month',
  db.transactions.aggregate([
    { $group: { _id: { $dateToString: { format: '%Y-%m', date: '$createdAt' } },
                transactionCount: { $sum: 1 }, totalAmount: { $sum: '$amount' } } },
    { $sort: { _id: 1 } }
  ]));


// 11. INTERMEDIATE: employees who approved at least one loan (SQL: subquery with IN).
//     MongoDB idiom: run the "subquery" first, then use its result in $in.
//     SQL: SELECT full_name, role FROM employees WHERE id IN
//            (SELECT approved_by_employee_id FROM loans WHERE approved_by_employee_id IS NOT NULL);
var approverIds = db.loans.distinct('approvedByEmployeeId');     // distinct skips missing fields
show('11. employees who approved loans',
  db.employees.find({ _id: { $in: approverIds } }, { _id: 0, fullName: 1, role: 1 }));


// 12. INTERMEDIATE: accounts with an above-average balance (SQL: scalar subquery)
//     SQL: SELECT account_number, balance FROM accounts
//          WHERE balance > (SELECT AVG(balance) FROM accounts) ORDER BY balance DESC;
var avgBalance = db.accounts.aggregate([{ $group: { _id: null, avg: { $avg: '$balance' } } }]).toArray()[0].avg;
show('12. above-average balance (average = ' + avgBalance.toFixed(2) + ')',
  db.accounts.find({ balance: { $gt: avgBalance } }, { _id: 0, accountNumber: 1, balance: 1 }).sort({ balance: -1 }));


// 13. ADVANCED: customers whose total balance across all accounts exceeds 10000
//     SQL: SELECT c.full_name, SUM(a.balance) AS total_balance FROM customers c
//          JOIN accounts a ON a.customer_id = c.id GROUP BY c.id, c.full_name
//          HAVING SUM(a.balance) > 10000 ORDER BY total_balance DESC;
//     HAVING in MongoDB is simply a $match placed AFTER the $group.
show('13. customers with total balance over 10000',
  db.accounts.aggregate([
    { $group: { _id: '$customerId', totalBalance: { $sum: '$balance' } } },
    { $match: { totalBalance: { $gt: 10000 } } },                       // = HAVING
    { $lookup: { from: 'customers', localField: '_id', foreignField: '_id', as: 'c' } },
    { $project: { _id: 0, fullName: { $first: '$c.fullName' }, totalBalance: 1 } },
    { $sort: { totalBalance: -1 } }
  ]));
// The SQL file also shows the classic mistake WHERE SUM(...) > 10000 (aggregates are not
// allowed in WHERE). The MongoDB version of that mistake is a $match BEFORE the $group:
// it filters single accounts, not customer totals. Order of stages is the logic.


// 14. ADVANCED: rank accounts by balance within their own account type (window function)
//     SQL: RANK() OVER (PARTITION BY account_type ORDER BY balance DESC)
show('14. rank within account type',
  db.accounts.aggregate([
    { $setWindowFields: { partitionBy: '$accountType', sortBy: { balance: -1 },
                          output: { rankInType: { $rank: {} } } } },
    { $project: { _id: 0, accountNumber: 1, accountType: 1, balance: 1, rankInType: 1 } },
    { $sort: { accountType: 1, rankInType: 1 } }
  ]));


// 15. ADVANCED: for each sending account, the previous and next transaction amount
//     SQL: LAG(amount) / LEAD(amount) OVER (PARTITION BY from_account_id ORDER BY created_at)
//     MongoDB: $shift with by: -1 (previous row) or by: 1 (next row).
show('15. previous / next amount per account',
  db.transactions.aggregate([
    { $match: { fromAccountId: { $exists: true } } },
    { $setWindowFields: { partitionBy: '$fromAccountId', sortBy: { createdAt: 1 },
        output: {
          prevAmount: { $shift: { output: '$amount', by: -1 } },
          nextAmount: { $shift: { output: '$amount', by: 1 } }
        } } },
    { $project: { _id: 0, fromAccountId: 1, transactionId: '$_id', amount: 1, createdAt: 1, prevAmount: 1, nextAmount: 1 } },
    { $sort: { fromAccountId: 1, createdAt: 1 } }
  ]));


// 16. ADVANCED: running total of outgoing amounts per account over time
//     SQL: SUM(amount) OVER (PARTITION BY from_account_id ORDER BY created_at
//                            ROWS BETWEEN UNBOUNDED PRECEDING AND CURRENT ROW)
show('16. running outflow per account',
  db.transactions.aggregate([
    { $match: { fromAccountId: { $exists: true } } },
    { $setWindowFields: { partitionBy: '$fromAccountId', sortBy: { createdAt: 1 },
        output: { runningOutflow: { $sum: '$amount', window: { documents: ['unbounded', 'current'] } } } } },
    { $project: { _id: 0, fromAccountId: 1, createdAt: 1, amount: 1, runningOutflow: 1 } },
    { $sort: { fromAccountId: 1, createdAt: 1 } }
  ]));


// 17. ADVANCED: the 2 largest completed transactions PER sending account
//     SQL: CTE + ROW_NUMBER() OVER (PARTITION BY from_account_id ORDER BY amount DESC), rn <= 2
show('17. top 2 transactions per account',
  db.transactions.aggregate([
    { $match: { status: 'completed', fromAccountId: { $exists: true } } },
    { $setWindowFields: { partitionBy: '$fromAccountId', sortBy: { amount: -1 },
                          output: { rn: { $documentNumber: {} } } } },
    { $match: { rn: { $lte: 2 } } },
    { $project: { _id: 0, fromAccountId: 1, transactionId: '$_id', amount: 1, createdAt: 1 } },
    { $sort: { fromAccountId: 1, amount: -1 } }
  ]));


// 18. ADVANCED: full customer financial picture (balance + money sent + approved loans)
//     SQL: three CTEs (balances, outgoing, loan_exposure) LEFT JOINed onto customers.
//     MongoDB: one pipeline; each CTE becomes a $lookup, and $sum of an empty array is 0
//     (SQL: COALESCE).
show('18. customer financial picture',
  db.customers.aggregate([
    { $lookup: { from: 'accounts', localField: '_id', foreignField: 'customerId', as: 'accts' } },
    { $lookup: {
        from: 'transactions',
        let: { ids: '$accts._id' },
        pipeline: [ { $match: { status: 'completed', $expr: { $in: ['$fromAccountId', '$$ids'] } } } ],
        as: 'sent'
    } },
    { $lookup: {
        from: 'loans',
        let: { cid: '$_id' },
        pipeline: [ { $match: { status: 'approved', $expr: { $eq: ['$customerId', '$$cid'] } } } ],
        as: 'loanDocs'
    } },
    { $project: { _id: 0, fullName: 1,
        totalBalance: { $sum: '$accts.balance' },
        totalSent:    { $sum: '$sent.amount' },
        totalLoans:   { $sum: '$loanDocs.principalAmount' } } },
    { $sort: { totalBalance: -1, fullName: 1 } }
  ]));


// 19. ADVANCED: potentially suspicious rapid transactions - another completed transaction from
//     the same account within 60 minutes (SQL: correlated EXISTS subquery).
//     MongoDB: no correlated subquery needed. Sort each account's transactions by time and look at
//     the neighbours with a window function: if the nearest neighbour is within 60 minutes,
//     a close pair exists.
//     With the seed data this returns nothing (and neither does the SQL version). To see it fire:
//       db.transactions.insertOne({ fromAccountId: 3, amount: 20, currency: 'USD', transactionType: 'withdrawal',
//         status: 'completed', createdAt: ISODate('2026-01-08T18:40:00Z') })   // 20 minutes after TXN-5
show('19. rapid transactions (<= 60 minutes apart)',
  db.transactions.aggregate([
    { $match: { status: 'completed', fromAccountId: { $exists: true } } },
    { $setWindowFields: { partitionBy: '$fromAccountId', sortBy: { createdAt: 1 },
        output: {
          prevTime: { $shift: { output: '$createdAt', by: -1 } },
          nextTime: { $shift: { output: '$createdAt', by: 1 } }
        } } },
    { $addFields: {
        minutesToPrev: { $cond: [{ $ne: ['$prevTime', null] }, { $divide: [{ $subtract: ['$createdAt', '$prevTime'] }, 60000] }, null] },
        minutesToNext: { $cond: [{ $ne: ['$nextTime', null] }, { $divide: [{ $subtract: ['$nextTime', '$createdAt'] }, 60000] }, null] }
    } },
    { $match: { $or: [{ minutesToPrev: { $lte: 60 } }, { minutesToNext: { $lte: 60 } }] } },
    { $project: { _id: 0, fromAccountId: 1, transactionId: '$_id', amount: 1, createdAt: 1 } },
    { $sort: { fromAccountId: 1, createdAt: 1 } }
  ]));


// 20. ADVANCED: combined report - failed/reversed transactions (from the transaction_report
//     VIEW) plus account-level audit_log entries, in one list. SQL: UNION ALL -> $unionWith.
//     (The SQL audit_log starts empty because triggers fill it; here two example entries are
//     seeded, so this query returns 2 more rows than its SQL twin.)
//     SQL: SELECT 'transaction' AS source, ... FROM transaction_report WHERE status IN (...)
//          UNION ALL SELECT 'audit_log', ... FROM audit_log WHERE target_table = 'accounts'
//          ORDER BY created_at DESC;
show('20. failed/reversed transactions + account audit entries',
  db.transaction_report.aggregate([
    { $match: { status: { $in: ['reversed', 'failed'] } } },
    { $project: { _id: 0, source: { $literal: 'transaction' }, id: '$_id', detail: '$transactionType',
                  amount: 1, status: 1, createdAt: 1 } },
    { $unionWith: { coll: 'audit_log', pipeline: [
        { $match: { targetCollection: 'accounts' } },
        { $project: { _id: 0, source: { $literal: 'audit_log' }, id: '$_id', detail: '$action',
                      amount: { $literal: null }, status: '$targetCollection', createdAt: '$timestamp' } }
    ] } },
    { $sort: { createdAt: -1 } }
  ]));

// ============================================================================
// End of banking_queries.js
// ============================================================================
