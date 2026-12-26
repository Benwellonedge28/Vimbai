

# Sync v2 target schema specimen

D2 design. This template illustrates proposed scoped tables and constraints, not a migration to run on Vimbai. Replace @integer@ with INTEGER on SQLite or BIGINT on PostgreSQL. Replace @bytes@ with BLOB or BYTEA respectively. PostgreSQL executes in a verified schema with qualified references. SQLite must enforce foreign keys on the connection. This is an additive design below the wire layer. Existing generic tables stay intact until verified migration.

```sql
CREATE TABLE sync_v2_generation (
    deployment_id TEXT NOT NULL,
    book_id TEXT NOT NULL,
    generation TEXT NOT NULL,
    high_water @integer@ NOT NULL CHECK (high_water >= 0),
    PRIMARY KEY (deployment_id, book_id, generation)
);
CREATE TABLE sync_v2_active (
    deployment_id TEXT NOT NULL,
    book_id TEXT NOT NULL,
    generation TEXT NOT NULL,
    PRIMARY KEY (deployment_id, book_id),
    FOREIGN KEY (deployment_id, book_id, generation)
        REFERENCES sync_v2_generation (deployment_id, book_id, generation)
);
CREATE TABLE sync_v2_entry (
    deployment_id TEXT NOT NULL,
    book_id TEXT NOT NULL,
    generation TEXT NOT NULL,
    sequence @integer@ NOT NULL CHECK (sequence > 0),
    entry_id TEXT NOT NULL,
    actor_id TEXT NOT NULL,
    device_id TEXT NOT NULL,
    envelope @bytes@ NOT NULL CHECK (length(envelope) > 0),
    envelope_sha256 @bytes@ NOT NULL CHECK (length(envelope_sha256) = 32),
    immutable_sha256 @bytes@ CHECK (immutable_sha256 IS NULL OR length(immutable_sha256) = 32),
    origin TEXT NOT NULL CHECK (origin IN ('legacy', 'v2')),
    CHECK ((origin = 'legacy' AND immutable_sha256 IS NULL)
        OR (origin = 'v2' AND immutable_sha256 IS NOT NULL)),
    PRIMARY KEY (deployment_id, book_id, generation, sequence),
    UNIQUE (deployment_id, book_id, generation, entry_id),
    FOREIGN KEY (deployment_id, book_id, generation)
        REFERENCES sync_v2_generation (deployment_id, book_id, generation)
);
CREATE TABLE sync_v2_batch (
    deployment_id TEXT NOT NULL,
    book_id TEXT NOT NULL,
    generation TEXT NOT NULL,
    actor_id TEXT NOT NULL,
    device_id TEXT NOT NULL,
    batch_id TEXT NOT NULL,
    request_sha256 @bytes@ NOT NULL CHECK (length(request_sha256) = 32),
    committed_high_water @integer@ NOT NULL CHECK (committed_high_water >= 0),
    receipt @bytes@ NOT NULL CHECK (length(receipt) > 0),
    PRIMARY KEY (deployment_id, book_id, generation, actor_id, device_id, batch_id),
    FOREIGN KEY (deployment_id, book_id, generation)
        REFERENCES sync_v2_generation (deployment_id, book_id, generation)
);
CREATE TABLE sync_v2_record_revision (
    deployment_id TEXT NOT NULL,
    book_id TEXT NOT NULL,
    generation TEXT NOT NULL,
    record_key TEXT NOT NULL,
    revision @integer@ NOT NULL CHECK (revision > 0),
    last_sequence @integer@ NOT NULL CHECK (last_sequence > 0),
    PRIMARY KEY (deployment_id, book_id, generation, record_key),
    FOREIGN KEY (deployment_id, book_id, generation, last_sequence)
        REFERENCES sync_v2_entry (deployment_id, book_id, generation, sequence)
);
```

Treat generation as a namespace for staging and physical access. Only one active generation exists per Book. When changing generation, preserve immutable entry identity and replay evidence for the entire supported replay horizon before exposing new writes, even if historical receipt references use an older generation. Lease cursors use the active generation as a fence; batch identity and immutable replay cannot disappear after a generation switch. Never serve a staging generation.

The SQL keys enforce shape and scoped uniqueness. Application validation additionally enforces typed bound integer parameters, nonempty curated identifiers, exact fingerprints, continuity, scoped device/subject authority and canonical receipts. For SQLite bind integers and byte blobs through the typed adapter and verify imported values' storage classes during backfill. Persistent schema checks for SQLite storage classes and PostgreSQL migration permissions are provider release requirements. An entry receipt's resulting claim revision and stale replacement flag must remain reproducible via immutable entry outcome evidence. A finalized per-entry result column or companion table and audited authority/cursor tables remain pending; do not register this specimen in the migration sequence as a complete schema.

Static specimen checks use Python SQLite in an isolated memory connection. They validate constraints only. Release requires real provider migration and lock order, backups, atomic writes, exact v2 response replay and verified interrupted activation.
