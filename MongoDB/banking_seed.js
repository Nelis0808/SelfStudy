// ============================================================================
// BANKING SEED - realistic MongoDB bank database (mongosh script)
// The MongoDB twin of ../SQL/banking_schema.sql: same bank, same data, document model.
//
// Run it (database name "bank"):
//   mongosh "mongodb://localhost:27017/bank" --file banking_seed.js
// or, inside mongosh:
//   use bank
//   load('banking_seed.js')
// Safe to re-run: it drops and rebuilds every collection.
// ============================================================================
//
// DOCUMENT-MODEL DECISIONS (compare with the 7 SQL tables)
//   customers     one document per customer. The SQL `address` text column became an
//                 EMBEDDED sub-document { street, city } - it is only ever read with its
//                 customer, so it lives inside it.
//   accounts      REFERENCES its owner by customerId (a customer's accounts grow over time and
//                 are queried on their own). The SQL `cards` table is EMBEDDED as the array
//                 `cards`: a handful per account, never queried without the account.
//   transactions  its own collection, REFERENCING accounts by id. It grows without bound and
//                 is queried by account and date, so it must NOT be embedded (16 MB document
//                 limit, huge arrays). Absent counterparties (cash deposit / ATM withdrawal)
//                 are simply left OUT instead of storing NULL.
//   loans         own collection (own lifecycle: pending -> approved -> closed).
//   employees     own collection.
//   audit_log     SQL fills it with triggers. MongoDB has no triggers: write audit entries
//                 from your application, or from a change-stream worker (lesson 6.2).
//   _id           we reuse the SQL integer ids so you can compare rows 1:1. In real projects
//                 MongoDB's default ObjectId is the usual choice.
//   Names         camelCase (accountNumber) instead of snake_case (account_number): a
//                 MongoDB convention, because field names are stored in every document.
//   Money         plain numbers here to stay readable. For real money use Decimal128
//                 (NumberDecimal('12.34')) to avoid floating-point rounding (lesson 3.5).
// ============================================================================

// ----------------------------------------------------------------------------
// Clean slate
// ----------------------------------------------------------------------------
['customer_summary', 'transaction_report'].forEach(function (v) { db.getCollection(v).drop(); });
['audit_log', 'loans', 'transactions', 'accounts', 'employees', 'customers'].forEach(function (c) {
  db.getCollection(c).drop();
});

// ----------------------------------------------------------------------------
// Collections with $jsonSchema validators (SQL: CREATE TABLE + CHECK constraints)
// ----------------------------------------------------------------------------
db.createCollection('customers', {
  validator: { $jsonSchema: {
    bsonType: 'object',
    required: ['fullName', 'email', 'dateOfBirth', 'nationalId', 'isActive'],
    properties: {
      fullName:    { bsonType: 'string', minLength: 1 },
      email:       { bsonType: 'string', pattern: '^.+@.+$' },
      dateOfBirth: { bsonType: 'date' },
      nationalId:  { bsonType: 'string' },    // sensitive PII: restrict with roles/views
      address:     { bsonType: 'object', properties: { street: { bsonType: 'string' }, city: { bsonType: 'string' } } },
      isActive:    { bsonType: 'bool' }
    }
  } }
});

db.createCollection('employees', {
  validator: { $jsonSchema: {
    bsonType: 'object',
    required: ['fullName', 'role', 'email', 'hashedPassword', 'isActive'],
    properties: {
      role:           { enum: ['teller', 'manager', 'admin', 'auditor'] },
      email:          { bsonType: 'string' },
      // PLACEHOLDER strings only. Real systems hash with bcrypt/argon2 in the APPLICATION.
      hashedPassword: { bsonType: 'string' },
      isActive:       { bsonType: 'bool' }
    }
  } }
});

db.createCollection('accounts', {
  validator: { $jsonSchema: {
    bsonType: 'object',
    required: ['customerId', 'accountNumber', 'accountType', 'balance', 'currency', 'status'],
    properties: {
      accountType: { enum: ['checking', 'savings', 'loan'] },
      balance:     { bsonType: 'number', minimum: 0 },     // SQL: CHECK (balance >= 0)
      status:      { enum: ['active', 'frozen', 'closed'] },
      cards: {
        bsonType: 'array',
        items: {
          bsonType: 'object',
          required: ['cardNumberHash', 'cardType', 'expiryDate'],
          properties: {
            // Only a hash of the card number is stored - never the plaintext number.
            cardNumberHash: { bsonType: 'string' },
            cardType:       { enum: ['debit', 'credit'] },
            expiryDate:     { bsonType: 'string', pattern: '^[0-9]{4}-[0-9]{2}$' },
            dailyLimit:     { bsonType: 'number', minimum: 0 }
          }
        }
      }
    }
  } }
});

db.createCollection('transactions', {
  validator: { $jsonSchema: {
    bsonType: 'object',
    required: ['amount', 'currency', 'transactionType', 'status', 'createdAt'],
    properties: {
      amount:          { bsonType: 'number', minimum: 0.01 },   // SQL: CHECK (amount > 0)
      transactionType: { enum: ['deposit', 'withdrawal', 'transfer', 'fee'] },
      status:          { enum: ['pending', 'completed', 'failed', 'reversed'] },
      createdAt:       { bsonType: 'date' }
    }
  } }
});

db.createCollection('loans', {
  validator: { $jsonSchema: {
    bsonType: 'object',
    required: ['customerId', 'accountId', 'principalAmount', 'interestRate', 'termMonths', 'status'],
    properties: {
      principalAmount: { bsonType: 'number', minimum: 0.01 },
      interestRate:    { bsonType: 'number', minimum: 0 },
      termMonths:      { bsonType: 'number', minimum: 1 },
      status:          { enum: ['pending', 'approved', 'rejected', 'closed', 'defaulted'] }
    }
  } }
});

db.createCollection('audit_log', {
  validator: { $jsonSchema: {
    bsonType: 'object',
    required: ['action', 'targetCollection', 'targetId', 'timestamp'],
    properties: { action: { bsonType: 'string' }, targetCollection: { bsonType: 'string' }, timestamp: { bsonType: 'date' } }
  } }
});

// ----------------------------------------------------------------------------
// Sample data (identical to the SQL seed: 10 customers, 5 employees, 15 accounts,
// 40 transactions, 5 cards (embedded in accounts), 3 loans)
// ----------------------------------------------------------------------------
db.customers.insertMany([
  { _id: 1, fullName: 'Amara Osei', email: 'amara.osei@example.com', phone: '+233-20-555-0101', dateOfBirth: ISODate('1988-03-14T00:00:00Z'), nationalId: 'GH-NID-10001', address: { street: '12 Liberation Rd', city: 'Accra' }, isActive: true, createdAt: ISODate('2026-01-01T00:00:00Z') },
  { _id: 2, fullName: 'Liam Chen', email: 'liam.chen@example.com', phone: '+1-415-555-0102', dateOfBirth: ISODate('1992-07-22T00:00:00Z'), nationalId: 'US-SSN-10002', address: { street: '445 Market St', city: 'San Francisco' }, isActive: true, createdAt: ISODate('2026-01-01T00:00:00Z') },
  { _id: 3, fullName: 'Sofia Rinaldi', email: 'sofia.rinaldi@example.com', phone: '+39-345-555-0103', dateOfBirth: ISODate('1990-04-12T00:00:00Z'), nationalId: 'IT-CF-10003', address: { street: 'Via Roma 12', city: 'Milan' }, isActive: true, createdAt: ISODate('2026-01-01T00:00:00Z') },
  { _id: 4, fullName: 'Noah Andersen', email: 'noah.andersen@example.com', phone: '+45-20-555-0104', dateOfBirth: ISODate('1985-11-03T00:00:00Z'), nationalId: 'DK-CPR-10004', address: { street: 'Norrebrogade 8', city: 'Copenhagen' }, isActive: true, createdAt: ISODate('2026-01-01T00:00:00Z') },
  { _id: 5, fullName: 'Priya Sharma', email: 'priya.sharma@example.com', phone: '+91-98-5550-0105', dateOfBirth: ISODate('1995-01-27T00:00:00Z'), nationalId: 'IN-AAD-10005', address: { street: 'MG Road 45', city: 'Bengaluru' }, isActive: true, createdAt: ISODate('2026-01-01T00:00:00Z') },
  { _id: 6, fullName: 'Carlos Mendoza', email: 'carlos.mendoza@example.com', phone: '+52-55-5550-0106', dateOfBirth: ISODate('1979-09-19T00:00:00Z'), nationalId: 'MX-CURP-10006', address: { street: 'Av. Reforma 100', city: 'Mexico City' }, isActive: true, createdAt: ISODate('2026-01-01T00:00:00Z') },
  { _id: 7, fullName: 'Fatima Al-Sayed', email: 'fatima.alsayed@example.com', phone: '+971-50-555-0107', dateOfBirth: ISODate('1993-06-30T00:00:00Z'), nationalId: 'AE-EID-10007', address: { street: 'Sheikh Zayed Rd', city: 'Dubai' }, isActive: true, createdAt: ISODate('2026-01-01T00:00:00Z') },
  { _id: 8, fullName: 'Emeka Nwosu', email: 'emeka.nwosu@example.com', phone: '+234-80-555-0108', dateOfBirth: ISODate('1982-12-08T00:00:00Z'), nationalId: 'NG-NIN-10008', address: { street: '5 Awolowo Rd', city: 'Lagos' }, isActive: true, createdAt: ISODate('2026-01-01T00:00:00Z') },
  { _id: 9, fullName: 'Hana Kobayashi', email: 'hana.kobayashi@example.com', phone: '+81-90-5550-0109', dateOfBirth: ISODate('1997-02-16T00:00:00Z'), nationalId: 'JP-MYN-10009', address: { street: '2-3-1 Shibuya', city: 'Tokyo' }, isActive: true, createdAt: ISODate('2026-01-01T00:00:00Z') },
  { _id: 10, fullName: 'Oliver Smith', email: 'oliver.smith@example.com', phone: '+44-20-7946-0110', dateOfBirth: ISODate('1989-08-25T00:00:00Z'), nationalId: 'UK-NINO-10010', address: { street: '21 Baker St', city: 'London' }, isActive: false, createdAt: ISODate('2026-01-01T00:00:00Z') }
]);

// hashedPassword values are placeholder strings, NOT real hashes and NOT usable for login.
db.employees.insertMany([
  { _id: 1, fullName: 'Grace Mensah', role: 'teller', email: 'grace.mensah@bank.example.com', hashedPassword: '$2b$12$placeholderHashValueTeller0001', isActive: true, createdAt: ISODate('2026-01-01T00:00:00Z') },
  { _id: 2, fullName: 'David Kim', role: 'manager', email: 'david.kim@bank.example.com', hashedPassword: '$2b$12$placeholderHashValueManager0002', isActive: true, createdAt: ISODate('2026-01-01T00:00:00Z') },
  { _id: 3, fullName: 'Isabella Cruz', role: 'admin', email: 'isabella.cruz@bank.example.com', hashedPassword: '$2b$12$placeholderHashValueAdmin00003', isActive: true, createdAt: ISODate('2026-01-01T00:00:00Z') },
  { _id: 4, fullName: 'Thomas Weber', role: 'auditor', email: 'thomas.weber@bank.example.com', hashedPassword: '$2b$12$placeholderHashValueAuditor0004', isActive: true, createdAt: ISODate('2026-01-01T00:00:00Z') },
  { _id: 5, fullName: 'Ngozi Adeyemi', role: 'teller', email: 'ngozi.adeyemi@bank.example.com', hashedPassword: '$2b$12$placeholderHashValueTeller0005', isActive: true, createdAt: ISODate('2026-01-01T00:00:00Z') }
]);

// `cards` is an embedded array (see decisions above).
db.accounts.insertMany([
  { _id: 1, customerId: 1, accountNumber: 'ACC-100001', accountType: 'checking', balance: 3250.75, currency: 'GHS', openedAt: ISODate('2026-01-01T00:00:00Z'), status: 'active', cards: [{ cardNumberHash: 'hash_a1b2c3d4e5f6000000000000000000000000000000000001', cardType: 'debit', expiryDate: '2028-06', isActive: true, dailyLimit: 1000 }] },
  { _id: 2, customerId: 1, accountNumber: 'ACC-100002', accountType: 'savings', balance: 12000, currency: 'GHS', openedAt: ISODate('2026-01-01T00:00:00Z'), status: 'active' },
  { _id: 3, customerId: 2, accountNumber: 'ACC-100003', accountType: 'checking', balance: 5400.1, currency: 'USD', openedAt: ISODate('2026-01-01T00:00:00Z'), status: 'active', cards: [{ cardNumberHash: 'hash_a1b2c3d4e5f6000000000000000000000000000000000002', cardType: 'debit', expiryDate: '2027-11', isActive: true, dailyLimit: 1500 }] },
  { _id: 4, customerId: 2, accountNumber: 'ACC-100004', accountType: 'savings', balance: 22000, currency: 'USD', openedAt: ISODate('2026-01-01T00:00:00Z'), status: 'active' },
  { _id: 5, customerId: 3, accountNumber: 'ACC-100005', accountType: 'checking', balance: 875.4, currency: 'EUR', openedAt: ISODate('2026-01-01T00:00:00Z'), status: 'active', cards: [{ cardNumberHash: 'hash_a1b2c3d4e5f6000000000000000000000000000000000003', cardType: 'credit', expiryDate: '2029-02', isActive: true, dailyLimit: 3000 }] },
  { _id: 6, customerId: 4, accountNumber: 'ACC-100006', accountType: 'savings', balance: 9800, currency: 'DKK', openedAt: ISODate('2026-01-01T00:00:00Z'), status: 'active' },
  { _id: 7, customerId: 4, accountNumber: 'ACC-100007', accountType: 'checking', balance: 150, currency: 'DKK', openedAt: ISODate('2026-01-01T00:00:00Z'), status: 'frozen' },
  { _id: 8, customerId: 5, accountNumber: 'ACC-100008', accountType: 'checking', balance: 6200, currency: 'INR', openedAt: ISODate('2026-01-01T00:00:00Z'), status: 'active', cards: [{ cardNumberHash: 'hash_a1b2c3d4e5f6000000000000000000000000000000000004', cardType: 'debit', expiryDate: '2028-09', isActive: true, dailyLimit: 2000 }] },
  { _id: 9, customerId: 5, accountNumber: 'ACC-100009', accountType: 'savings', balance: 45000, currency: 'INR', openedAt: ISODate('2026-01-01T00:00:00Z'), status: 'active' },
  { _id: 10, customerId: 6, accountNumber: 'ACC-100010', accountType: 'checking', balance: 3000, currency: 'MXN', openedAt: ISODate('2026-01-01T00:00:00Z'), status: 'active' },
  { _id: 11, customerId: 7, accountNumber: 'ACC-100011', accountType: 'checking', balance: 18000, currency: 'AED', openedAt: ISODate('2026-01-01T00:00:00Z'), status: 'active', cards: [{ cardNumberHash: 'hash_a1b2c3d4e5f6000000000000000000000000000000000005', cardType: 'credit', expiryDate: '2027-05', isActive: true, dailyLimit: 5000 }] },
  { _id: 12, customerId: 8, accountNumber: 'ACC-100012', accountType: 'savings', balance: 4200, currency: 'NGN', openedAt: ISODate('2026-01-01T00:00:00Z'), status: 'active' },
  { _id: 13, customerId: 9, accountNumber: 'ACC-100013', accountType: 'checking', balance: 2750, currency: 'JPY', openedAt: ISODate('2026-01-01T00:00:00Z'), status: 'active' },
  { _id: 14, customerId: 10, accountNumber: 'ACC-100014', accountType: 'checking', balance: 0, currency: 'GBP', openedAt: ISODate('2026-01-01T00:00:00Z'), status: 'closed' },
  { _id: 15, customerId: 3, accountNumber: 'ACC-100015', accountType: 'loan', balance: 15000, currency: 'EUR', openedAt: ISODate('2026-01-01T00:00:00Z'), status: 'active' }
]);

// Cash deposits have no fromAccountId, ATM withdrawals have no toAccountId (field left out).
db.transactions.insertMany([
  { _id: 1, toAccountId: 1, amount: 1000, currency: 'GHS', transactionType: 'deposit', status: 'completed', referenceCode: 'TXN-000001', description: 'Initial deposit', createdAt: ISODate('2026-01-05T09:12:00Z') },
  { _id: 2, toAccountId: 2, amount: 5000, currency: 'GHS', transactionType: 'deposit', status: 'completed', referenceCode: 'TXN-000002', description: 'Savings top-up', createdAt: ISODate('2026-01-06T10:00:00Z') },
  { _id: 3, fromAccountId: 1, toAccountId: 2, amount: 500, currency: 'GHS', transactionType: 'transfer', status: 'completed', referenceCode: 'TXN-000003', description: 'Move to savings', createdAt: ISODate('2026-01-07T11:30:00Z') },
  { _id: 4, toAccountId: 3, amount: 2500, currency: 'USD', transactionType: 'deposit', status: 'completed', referenceCode: 'TXN-000004', description: 'Paycheck deposit', createdAt: ISODate('2026-01-08T08:45:00Z') },
  { _id: 5, fromAccountId: 3, amount: 200, currency: 'USD', transactionType: 'withdrawal', status: 'completed', referenceCode: 'TXN-000005', description: 'ATM withdrawal', createdAt: ISODate('2026-01-08T18:20:00Z') },
  { _id: 6, fromAccountId: 3, toAccountId: 4, amount: 1000, currency: 'USD', transactionType: 'transfer', status: 'completed', referenceCode: 'TXN-000006', description: 'Move to savings', createdAt: ISODate('2026-01-09T09:00:00Z') },
  { _id: 7, toAccountId: 4, amount: 3000, currency: 'USD', transactionType: 'deposit', status: 'completed', referenceCode: 'TXN-000007', description: 'Bonus deposit', createdAt: ISODate('2026-01-10T14:15:00Z') },
  { _id: 8, toAccountId: 5, amount: 400, currency: 'EUR', transactionType: 'deposit', status: 'completed', referenceCode: 'TXN-000008', description: 'Cash deposit', createdAt: ISODate('2026-01-11T09:30:00Z') },
  { _id: 9, fromAccountId: 5, amount: 50, currency: 'EUR', transactionType: 'fee', status: 'completed', referenceCode: 'TXN-000009', description: 'Monthly maintenance fee', createdAt: ISODate('2026-01-12T00:05:00Z') },
  { _id: 10, toAccountId: 6, amount: 2000, currency: 'DKK', transactionType: 'deposit', status: 'completed', referenceCode: 'TXN-000010', description: 'Salary deposit', createdAt: ISODate('2026-01-13T08:00:00Z') },
  { _id: 11, fromAccountId: 6, toAccountId: 7, amount: 300, currency: 'DKK', transactionType: 'transfer', status: 'completed', referenceCode: 'TXN-000011', description: 'Transfer to checking', createdAt: ISODate('2026-01-14T12:00:00Z') },
  { _id: 12, fromAccountId: 7, amount: 100, currency: 'DKK', transactionType: 'withdrawal', status: 'failed', referenceCode: 'TXN-000012', description: 'ATM withdrawal - declined', createdAt: ISODate('2026-01-14T12:30:00Z') },
  { _id: 13, toAccountId: 8, amount: 1500, currency: 'INR', transactionType: 'deposit', status: 'completed', referenceCode: 'TXN-000013', description: 'Client payment', createdAt: ISODate('2026-01-15T10:10:00Z') },
  { _id: 14, fromAccountId: 8, toAccountId: 9, amount: 1000, currency: 'INR', transactionType: 'transfer', status: 'completed', referenceCode: 'TXN-000014', description: 'Move to savings', createdAt: ISODate('2026-01-15T10:40:00Z') },
  { _id: 15, toAccountId: 9, amount: 8000, currency: 'INR', transactionType: 'deposit', status: 'completed', referenceCode: 'TXN-000015', description: 'Investment payout', createdAt: ISODate('2026-01-16T09:00:00Z') },
  { _id: 16, fromAccountId: 9, amount: 500, currency: 'INR', transactionType: 'withdrawal', status: 'completed', referenceCode: 'TXN-000016', description: 'Cash withdrawal', createdAt: ISODate('2026-01-17T16:20:00Z') },
  { _id: 17, toAccountId: 10, amount: 1200, currency: 'MXN', transactionType: 'deposit', status: 'completed', referenceCode: 'TXN-000017', description: 'Freelance payment', createdAt: ISODate('2026-01-18T11:00:00Z') },
  { _id: 18, fromAccountId: 10, amount: 300, currency: 'MXN', transactionType: 'withdrawal', status: 'completed', referenceCode: 'TXN-000018', description: 'ATM withdrawal', createdAt: ISODate('2026-01-19T19:00:00Z') },
  { _id: 19, toAccountId: 11, amount: 9000, currency: 'AED', transactionType: 'deposit', status: 'completed', referenceCode: 'TXN-000019', description: 'Business income', createdAt: ISODate('2026-01-20T08:30:00Z') },
  { _id: 20, fromAccountId: 11, amount: 1200, currency: 'AED', transactionType: 'withdrawal', status: 'completed', referenceCode: 'TXN-000020', description: 'Rent withdrawal', createdAt: ISODate('2026-01-20T09:00:00Z') },
  { _id: 21, toAccountId: 12, amount: 2200, currency: 'NGN', transactionType: 'deposit', status: 'completed', referenceCode: 'TXN-000021', description: 'Savings contribution', createdAt: ISODate('2026-01-21T07:45:00Z') },
  { _id: 22, fromAccountId: 12, amount: 50, currency: 'NGN', transactionType: 'fee', status: 'completed', referenceCode: 'TXN-000022', description: 'Monthly fee', createdAt: ISODate('2026-01-22T00:05:00Z') },
  { _id: 23, toAccountId: 13, amount: 1800, currency: 'JPY', transactionType: 'deposit', status: 'completed', referenceCode: 'TXN-000023', description: 'Salary deposit', createdAt: ISODate('2026-01-23T09:20:00Z') },
  { _id: 24, fromAccountId: 13, amount: 600, currency: 'JPY', transactionType: 'withdrawal', status: 'completed', referenceCode: 'TXN-000024', description: 'Cash withdrawal', createdAt: ISODate('2026-01-24T17:40:00Z') },
  { _id: 25, fromAccountId: 1, toAccountId: 3, amount: 150, currency: 'GHS', transactionType: 'transfer', status: 'completed', referenceCode: 'TXN-000025', description: 'International transfer', createdAt: ISODate('2026-01-25T10:00:00Z') },
  { _id: 26, fromAccountId: 2, amount: 700, currency: 'GHS', transactionType: 'withdrawal', status: 'completed', referenceCode: 'TXN-000026', description: 'Large cash withdrawal', createdAt: ISODate('2026-01-26T13:20:00Z') },
  { _id: 27, toAccountId: 1, amount: 900, currency: 'GHS', transactionType: 'deposit', status: 'pending', referenceCode: 'TXN-000027', description: 'Pending mobile deposit', createdAt: ISODate('2026-01-27T08:00:00Z') },
  { _id: 28, fromAccountId: 4, amount: 1500, currency: 'USD', transactionType: 'withdrawal', status: 'completed', referenceCode: 'TXN-000028', description: 'Wire transfer out', createdAt: ISODate('2026-01-27T09:15:00Z') },
  { _id: 29, toAccountId: 6, amount: 650, currency: 'DKK', transactionType: 'deposit', status: 'completed', referenceCode: 'TXN-000029', description: 'Refund', createdAt: ISODate('2026-01-28T10:45:00Z') },
  { _id: 30, fromAccountId: 9, toAccountId: 8, amount: 400, currency: 'INR', transactionType: 'transfer', status: 'reversed', referenceCode: 'TXN-000030', description: 'Reversed erroneous transfer', createdAt: ISODate('2026-01-28T15:00:00Z') },
  { _id: 31, toAccountId: 14, amount: 100, currency: 'GBP', transactionType: 'deposit', status: 'completed', referenceCode: 'TXN-000031', description: 'Final deposit before close', createdAt: ISODate('2026-01-29T09:00:00Z') },
  { _id: 32, fromAccountId: 14, amount: 100, currency: 'GBP', transactionType: 'withdrawal', status: 'completed', referenceCode: 'TXN-000032', description: 'Account closure withdrawal', createdAt: ISODate('2026-01-29T09:30:00Z') },
  { _id: 33, toAccountId: 5, amount: 220, currency: 'EUR', transactionType: 'deposit', status: 'completed', referenceCode: 'TXN-000033', description: 'Cash deposit', createdAt: ISODate('2026-01-30T11:00:00Z') },
  { _id: 34, toAccountId: 11, amount: 3000, currency: 'AED', transactionType: 'deposit', status: 'completed', referenceCode: 'TXN-000034', description: 'Client payment', createdAt: ISODate('2026-01-31T08:00:00Z') },
  { _id: 35, fromAccountId: 11, toAccountId: 12, amount: 500, currency: 'AED', transactionType: 'transfer', status: 'completed', referenceCode: 'TXN-000035', description: 'Cross-currency transfer', createdAt: ISODate('2026-02-01T09:00:00Z') },
  { _id: 36, toAccountId: 2, amount: 1000, currency: 'GHS', transactionType: 'deposit', status: 'completed', referenceCode: 'TXN-000036', description: 'Interest credit', createdAt: ISODate('2026-02-01T00:00:00Z') },
  { _id: 37, toAccountId: 4, amount: 500, currency: 'USD', transactionType: 'deposit', status: 'completed', referenceCode: 'TXN-000037', description: 'Interest credit', createdAt: ISODate('2026-02-01T00:00:00Z') },
  { _id: 38, toAccountId: 9, amount: 750, currency: 'INR', transactionType: 'deposit', status: 'completed', referenceCode: 'TXN-000038', description: 'Interest credit', createdAt: ISODate('2026-02-01T00:00:00Z') },
  { _id: 39, fromAccountId: 3, amount: 25, currency: 'EUR', transactionType: 'fee', status: 'completed', referenceCode: 'TXN-000039', description: 'Card replacement fee', createdAt: ISODate('2026-02-02T10:00:00Z') },
  { _id: 40, toAccountId: 13, amount: 300, currency: 'JPY', transactionType: 'deposit', status: 'completed', referenceCode: 'TXN-000040', description: 'Gift deposit', createdAt: ISODate('2026-02-03T12:00:00Z') }
]);

// mongosh stores whole numbers such as 36 as BSON int32 and 4.5 as double automatically.
db.loans.insertMany([
  { _id: 1, customerId: 3, accountId: 15, principalAmount: 15000, interestRate: 4.5, termMonths: 36, status: 'approved', approvedAt: ISODate('2026-01-10T10:00:00Z'), approvedByEmployeeId: 2 },
  { _id: 2, customerId: 6, accountId: 10, principalAmount: 8000, interestRate: 6.2, termMonths: 24, status: 'pending' },
  { _id: 3, customerId: 9, accountId: 13, principalAmount: 20000, interestRate: 3.9, termMonths: 60, status: 'approved', approvedAt: ISODate('2026-01-15T09:30:00Z'), approvedByEmployeeId: 3 }
]);

// Two example audit entries. In SQL a trigger writes these automatically; in MongoDB your
// application or a change-stream worker does (lesson 6.2).
db.audit_log.insertMany([
  { _id: 1, employeeId: 2, action: 'UPDATE', targetCollection: 'accounts', targetId: 7, oldValue: { status: 'active' }, newValue: { status: 'frozen' }, ipAddress: '10.0.0.12', timestamp: ISODate('2026-01-14T12:45:00Z') },
  { _id: 2, employeeId: 3, action: 'UPDATE', targetCollection: 'accounts', targetId: 14, oldValue: { status: 'active', balance: 100 }, newValue: { status: 'closed', balance: 0 }, ipAddress: '10.0.0.15', timestamp: ISODate('2026-01-29T09:35:00Z') }
]);

// ----------------------------------------------------------------------------
// Indexes (SQL: CREATE INDEX ...). _id is indexed automatically.
// ----------------------------------------------------------------------------
db.customers.createIndex({ email: 1 }, { unique: true });
db.customers.createIndex({ nationalId: 1 }, { unique: true });
db.employees.createIndex({ email: 1 }, { unique: true });
db.accounts.createIndex({ accountNumber: 1 }, { unique: true });
db.accounts.createIndex({ customerId: 1 });
db.accounts.createIndex({ status: 1 });
db.transactions.createIndex({ referenceCode: 1 }, { unique: true });
db.transactions.createIndex({ fromAccountId: 1, createdAt: 1 });
db.transactions.createIndex({ toAccountId: 1, createdAt: 1 });
db.loans.createIndex({ customerId: 1 });
db.audit_log.createIndex({ targetCollection: 1, targetId: 1 });

// ----------------------------------------------------------------------------
// Views (SQL: CREATE VIEW). A MongoDB view is a saved aggregation pipeline.
// ----------------------------------------------------------------------------

// customer_summary: safe, read-only view for TELLER-level roles. Leaves out nationalId,
// address and dateOfBirth (PII).
db.createView('customer_summary', 'customers', [
  { $lookup: { from: 'accounts', localField: '_id', foreignField: 'customerId', as: 'accts' } },
  { $project: {
      fullName: 1, email: 1, isActive: 1,
      numberOfAccounts: { $size: '$accts' },
      totalBalance: { $sum: '$accts.balance' }
  } }
]);

// transaction_report: for AUDITOR-level roles. Account numbers instead of internal ids.
db.createView('transaction_report', 'transactions', [
  { $lookup: { from: 'accounts', localField: 'fromAccountId', foreignField: '_id', as: 'fa' } },
  { $lookup: { from: 'accounts', localField: 'toAccountId',   foreignField: '_id', as: 'ta' } },
  { $project: {
      amount: 1, currency: 1, transactionType: 1, status: 1, referenceCode: 1, createdAt: 1,
      fromAccountNumber: { $first: '$fa.accountNumber' },
      toAccountNumber:   { $first: '$ta.accountNumber' }
  } }
]);

// ----------------------------------------------------------------------------
// Roles & permissions (documented as comments, like the SQL file). MongoDB DOES have a real
// role system (unlike SQLite) - see lesson 6.3 for the commands. Sketch:
//   db.createRole({ role: 'tellerRole',  privileges: [
//     { resource: { db: 'bank', collection: 'customer_summary' }, actions: ['find'] },
//     { resource: { db: 'bank', collection: 'transactions' },     actions: ['find', 'insert'] } ], roles: [] });
//   db.createRole({ role: 'auditorRole', privileges: [
//     { resource: { db: 'bank', collection: 'transaction_report' }, actions: ['find'] },
//     { resource: { db: 'bank', collection: 'audit_log' },          actions: ['find'] } ], roles: [] });
// ----------------------------------------------------------------------------

print('banking_seed.js done: ' + db.customers.countDocuments() + ' customers, ' + db.accounts.countDocuments()
  + ' accounts, ' + db.transactions.countDocuments() + ' transactions, ' + db.loans.countDocuments() + ' loans');
