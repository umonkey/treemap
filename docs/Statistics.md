# Statistics

This document describes how to get statistics from the SQLite database.

All activity queries read the site history journal (`journal_entries`) and count distinct `actor_id` values for `entity_kind = 'tree'`. Activity from before the journal cutover exists only in deployments where the retired `migrate-tree-props` import ran; pre-cutover history is incomplete by design (ADR 0032).

## Monthly active users

Historic data, e.g. number per month:

```sql
SELECT strftime('%Y-%m-01', occurred_at, 'unixepoch') AS date, COUNT(DISTINCT actor_id) AS mau FROM journal_entries WHERE entity_kind = 'tree' GROUP BY date ORDER BY date DESC LIMIT 12;
```

Current month:

```sql
SELECT COUNT(DISTINCT actor_id) AS mau FROM journal_entries WHERE entity_kind = 'tree' AND occurred_at >= strftime('%s', 'now') - 86400 * 30;
```

## Daily active users

Historic data, e.g. number per day:

```sql
SELECT strftime('%Y-%m-%d', occurred_at, 'unixepoch') AS date, COUNT(DISTINCT actor_id) AS dau FROM journal_entries WHERE entity_kind = 'tree' GROUP BY date ORDER BY date DESC LIMIT 30;
```

## Last week active users

```sql
SELECT COUNT(DISTINCT actor_id) AS wau FROM journal_entries WHERE entity_kind = 'tree' AND occurred_at >= strftime('%s', 'now') - 86400 * 7;
```

## Trees added last week

```sql
SELECT COUNT(1) FROM trees WHERE added_at >= strftime('%s', 'now') - 86400 * 7;
```

## Trees updated last week

```sql
SELECT COUNT(1) FROM trees WHERE updated_at >= strftime('%s', 'now') - 86400 * 7;
```

## Most active users last week

```sql
SELECT t2.id, t2.name, COUNT(1) AS c FROM journal_entries t1 INNER JOIN users t2 ON t2.id = t1.actor_id WHERE t1.entity_kind = 'tree' AND t1.occurred_at >= strftime('%s', 'now') - 86400 * 7 GROUP BY t1.actor_id ORDER BY c DESC;
```

## Most active users last 30 days

This is the query used by `GET /api/stats/top-users` to build the top contributors leaderboard.

```sql
SELECT t2.id, t2.name, COUNT(1) AS c FROM journal_entries t1 INNER JOIN users t2 ON t2.id = t1.actor_id WHERE t1.entity_kind = 'tree' AND t1.occurred_at >= strftime('%s', 'now') - 86400 * 30 GROUP BY t1.actor_id ORDER BY c DESC LIMIT 5;
```
