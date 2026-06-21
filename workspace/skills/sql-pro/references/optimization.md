# Database Optimization & Indexing

Database optimization requires understanding the query planner, avoiding full table scans, and designing indexes that satisfy queries entirely.

## 1. Execution Plan Analysis
Always run `EXPLAIN ANALYZE` (PostgreSQL) or `EXPLAIN FORMAT=JSON` (MySQL) to see what the database actually executes.
- **Look for:** `Seq Scan` (Full table scan) on large tables.
- **Look for:** High cost `Nested Loop` joins without index support.
- **Look for:** `Sort` operations that spill to disk (requires increasing `work_mem` or adding an index).

## 2. Indexing Strategies
- **B-Tree:** Default for equality (`=`) and range (`<`, `>`) queries.
- **Covering Indexes:** Add an index that contains *all* columns requested by the `SELECT` and `WHERE` clauses. This allows an Index Only Scan, meaning the DB never reads the actual table data.
  *PostgreSQL:* `CREATE INDEX idx ON table (col1) INCLUDE (col2, col3);`
- **Partial Indexes:** Index only a subset of data to save space and update time.
  *PostgreSQL:* `CREATE INDEX idx_active ON users (email) WHERE active = true;`
- **Composite Indexes:** Column order matters! Follow the Rule of Thumb: **Equality first, Range second.** (e.g., if `WHERE tenant_id = 5 AND created_at > '2023-01-01'`, the index should be `(tenant_id, created_at)`).

## 3. Sargable Queries
Write queries so the database can use indexes. 
- **Non-Sargable (Bad):** `WHERE YEAR(created_at) = 2023` (forces table scan because a function is applied to the column).
- **Sargable (Good):** `WHERE created_at >= '2023-01-01' AND created_at < '2024-01-01'`

## 4. N+1 Query Prevention
Never execute SQL in a loop in application code. Use `IN` clauses, batching, or `JOIN`s to fetch related data in a single round trip.

## 5. Statistics and Vacuuming
Ensure `ANALYZE` (or Auto-vacuum) runs frequently so the query planner has up-to-date statistics on row distributions. A bad plan is often caused by stale stats.