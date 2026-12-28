

# Replay outcome and cursor lease schema specimen

Status D2. Apply this specimen only to an isolated design fixture after the [Batch 390 target specimen](migration-v2-ddl.md). Keep SQLite foreign keys enabled. Replace @integer@ with INTEGER or BIGINT, and @bytes@ with BLOB or BYTEA. Provider integration defines schema qualification, strict storage classes, bindings and bounded admission.

```sql
CREATE TABLE sync_v2_entry_outcome (
    deployment_id TEXT NOT NULL,
    book_id TEXT NOT NULL,
    generation TEXT NOT NULL,
    sequence @integer@ NOT NULL CHECK (sequence > 0),
    claim_revision @integer@ CHECK (claim_revision IS NULL OR claim_revision > 0),
    stale_replaced @integer@ NOT NULL CHECK (stale_replaced IN (0,1)),
    CHECK (stale_replaced = 0 OR claim_revision IS NOT NULL),
    PRIMARY KEY (deployment_id, book_id, generation, sequence),
    FOREIGN KEY (deployment_id, book_id, generation, sequence)
        REFERENCES sync_v2_entry (deployment_id, book_id, generation, sequence)
);
CREATE TABLE sync_v2_cursor_lease (
    handle_sha256 @bytes@ NOT NULL CHECK (length(handle_sha256) = 32),
    deployment_id TEXT NOT NULL,
    book_id TEXT NOT NULL,
    generation TEXT NOT NULL,
    actor_id TEXT NOT NULL,
    device_id TEXT NOT NULL,
    protocol_version @integer@ NOT NULL CHECK (protocol_version = 2),
    authority_stamp @bytes@ NOT NULL CHECK (length(authority_stamp) > 0),
    prior_end @integer@ NOT NULL CHECK (prior_end >= 0),
    high_water @integer@ NOT NULL CHECK (high_water > prior_end),
    issued_at @integer@ NOT NULL CHECK (issued_at >= 0),
    expires_at @integer@ NOT NULL CHECK (expires_at > issued_at),
    PRIMARY KEY (handle_sha256),
    FOREIGN KEY (deployment_id, book_id, generation)
        REFERENCES sync_v2_generation (deployment_id, book_id, generation)
);
CREATE INDEX sync_v2_cursor_lease_expiry ON sync_v2_cursor_lease (expires_at);
```

Provider transaction ensures outcome exists for each new v2 entry and only a v2 origin can receive one. Activation must detect missing, excess or legacy-origin outcomes. Enforce row authority and cursor generation with consistent reads. Store the exactly verified authority stamp, with a format owned by the qualified membership and policy projection. Purge expired leases independently of durable receipts. Exclude leases from operational sync export/restore. Both new tables require schema review, typed binder verification and provider-specific tests before registration.
