# Advanced SQL Query Patterns

Modern SQL relies heavily on set-based operations and Common Table Expressions (CTEs) to make complex logic readable and performant.

## 1. Common Table Expressions (CTEs)
Use CTEs (`WITH` clause) to break down complex queries into logical, readable steps instead of using deeply nested subqueries.
- **Materialization:** In PostgreSQL 12+, CTEs are inline by default. If a CTE is expensive and used multiple times, force materialization with `WITH cte_name AS MATERIALIZED (...)`.

## 2. Recursive CTEs
Use recursive CTEs for hierarchical data (trees, graphs, org charts).
```sql
WITH RECURSIVE org_chart AS (
  -- Anchor member
  SELECT id, name, manager_id, 1 as level
  FROM employees WHERE manager_id IS NULL
  UNION ALL
  -- Recursive member
  SELECT e.id, e.name, e.manager_id, o.level + 1
  FROM employees e
  JOIN org_chart o ON e.manager_id = o.id
)
SELECT * FROM org_chart;
```

## 3. Window Functions vs GROUP BY
Use window functions when you need to calculate aggregates but also retain the original row-level detail.
- **Top-N per group:** Use `ROW_NUMBER() OVER (PARTITION BY group_id ORDER BY created_at DESC)` to find the latest record per group without expensive self-joins.
- **Running Totals:** `SUM(amount) OVER (ORDER BY date)`
- **Lead/Lag:** Access previous or next rows directly without self-joins.

## 4. Upsert (MERGE)
Handle inserts and updates in a single atomic operation to prevent race conditions.
- **PostgreSQL:** `INSERT ... ON CONFLICT (id) DO UPDATE SET ...`
- **MySQL:** `INSERT ... ON DUPLICATE KEY UPDATE ...`

## 5. Existence Checks
Never use `SELECT COUNT(*)` to check if a record exists. It forces the database to scan and count all matches.
- **DO:** `WHERE EXISTS (SELECT 1 FROM table WHERE condition)`