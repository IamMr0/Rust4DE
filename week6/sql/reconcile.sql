-- All stored transactions; expected: Alice 20000, Bob 7000.
SELECT customer, SUM(amount_cents) AS total_cents
FROM transactions
GROUP BY customer
ORDER BY customer;

-- Apply the threshold per transaction, before grouping.
-- Expected at 8000 cents: Alice 20000.
SELECT customer, SUM(amount_cents) AS total_cents
FROM transactions
WHERE amount_cents >= 8000
GROUP BY customer
ORDER BY customer;

-- Expected after the first or second fixture load: 4 rows, 27000 cents.
SELECT COUNT(*) AS rows_loaded, SUM(amount_cents) AS total_cents
FROM transactions;
