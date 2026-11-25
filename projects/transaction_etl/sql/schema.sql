CREATE TABLE IF NOT EXISTS transactions (
    transaction_id TEXT PRIMARY KEY NOT NULL CHECK (length(trim(transaction_id)) > 0),
    customer TEXT NOT NULL CHECK (length(trim(customer)) > 0),
    amount_cents INTEGER NOT NULL CHECK (amount_cents >= 0)
);
