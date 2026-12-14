# MongoDB Learning Site

The MongoDB twin of the [SQL course](../SQL/): the same six sections, the same page layout and the same bank database, in the document model. Plain HTML, no build step, no server needed.

**Open `homepage.html` in your browser** and follow the sidebar. If you already know the SQL course, start with the [SQL to MongoDB cheat sheet](mongo_00_sql_to_mongodb.html).

## What is in this folder

| File | What it is |
|---|---|
| `homepage.html` | start page with the six section cards |
| `section_*.html` | one overview page per section |
| `mongo_01_...` to `mongo_39_...` | the 39 lessons (every page has runnable mongosh examples, a SQL comparison and a "Key points" box) |
| `mongo_00_sql_to_mongodb.html` | SQL to MongoDB translation cheat sheet |
| `banking_seed.js` | builds the `bank` database: 7 collections, `$jsonSchema` validators, indexes, 2 views, sample data |
| `banking_queries.js` | the same 20 queries as `../SQL/banking_queries.sql`, beginner to advanced, each with the SQL original in a comment |
| `style.css`, `main.js` | shared styling and copy buttons / find-on-page (same as the SQL site) |

### The sections

1. **MongoDB Basics** (8 lessons): documents, `find`, projection, operators, sorting, logic, null vs missing, arrays and embedded documents
2. **Modifying Data** (5): insert, update (operators, arrays, upsert), delete, `findOneAndUpdate`, `bulkWrite`
3. **Expressions & Functions** (5): accumulators, strings, dates, conditionals, types and `Decimal128`
4. **Joins, Grouping & Advanced Queries** (7): `$group`, `$lookup`, `$unionWith`/`$facet`/`$bucket`, sub-pipelines, window functions, `$graphLookup`, `$merge`/`$out`
5. **Schema Design** (7): validation, indexes, `explain`, views, embedding vs referencing, schema patterns, schema evolution
6. **Professional & Real-World** (7): transactions, change streams (the answer to triggers), users and roles, NoSQL injection, replication and sharding, backup and restore, drivers (Node.js and Python)

## Practice with the bank database

You need a MongoDB server and the `mongosh` shell. The quickest way is Docker:

```bash
docker run -d --name mongo -p 27017:27017 mongo:8
```

Other options: a free cluster on MongoDB Atlas, or a native install of MongoDB Community Server plus `mongosh`.

Load the data and run the 20 queries (Linux, macOS and Windows PowerShell, the commands are identical):

```bash
mongosh "mongodb://localhost:27017/bank" --file banking_seed.js
mongosh "mongodb://localhost:27017/bank" --file banking_queries.js
```

Or interactively:

```bash
mongosh "mongodb://localhost:27017/bank"
```

```js
load('banking_seed.js')       // safe to repeat: it drops and rebuilds the collections
load('banking_queries.js')
db.accounts.find({ balance: { $gt: 5000 } })
```

Handy Docker commands:

```bash
docker stop mongo        # stop (data is kept)
docker start mongo       # start again
docker rm -f mongo       # delete the container and ALL its data
```

Lessons 6.1 (transactions) and 6.2 (change streams) need a replica set, and lesson 6.3 shows authentication: they contain their own ready-to-paste Docker commands.

## Document model decisions (compared with the SQL bank)

| SQL | MongoDB | Why |
|---|---|---|
| `customers.address` (text) | embedded `address: { street, city }` | read with the customer, never alone |
| `cards` table | embedded array `accounts.cards` | a few per account, only shown with the account |
| `accounts.customer_id` FK | `customerId` reference | accounts are queried on their own and grow over time |
| `transactions` table | own collection, references accounts | unbounded growth, so it must not be embedded |
| `NULL` from_account_id | field left out | smaller documents, `$exists` works |
| `audit_log` filled by triggers | collection filled by application code or a change-stream worker | MongoDB has no triggers |
| `CHECK` constraints | `$jsonSchema` validators | same idea |

Integer `_id` values are reused from the SQL data so rows can be compared 1:1. In a real project the default `ObjectId` is the usual choice.

## How this was checked (please read)

No MongoDB server was available while writing this kit, so the examples were **not** run on a real `mongod`. Instead:

- `banking_seed.js`, `banking_queries.js` and the runnable examples on every lesson page (about 120 code blocks) were executed against an emulation of mongosh built on the open-source [mingo](https://github.com/kofrasa/mingo) query engine, including the `$jsonSchema` validators and unique indexes. All of them ran without errors.
- The 20 queries return the same number of rows as their SQL twins in `../SQL/banking_queries.sql`. The one deliberate difference is query 20: the SQL `audit_log` starts empty (triggers fill it) while the MongoDB seed has two example audit entries, so it returns 2 more rows.
- All HTML links were checked, and the layout was checked at desktop and phone width.

What an emulation **cannot** verify, so these parts were written from the MongoDB documentation and are marked as reference examples in the lessons: transactions, change streams, authentication and roles, `explain()` output, text and TTL indexes, time series collections, replication, sharding, `mongodump`/`mongorestore`, and the Node.js / Python driver code. If you find a command that does not work on your server version, it is a bug in this kit: please fix it and note the MongoDB version.

## Requirements

- A modern browser (the site works from `file://`, no web server needed)
- For the practice scripts: MongoDB 7 or 8 and `mongosh` (the lessons target 8.x; window functions need 5.0+, `$dateTrunc` / `$dateDiff` need 5.0+, `$median` needs 7.0+)
