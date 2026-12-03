

# Sync v2 schema expansion and legacy backfill

Status D2 for provider rollout. The [DDL specimen](migration-v2-ddl.md) defines proposed isolated target tables. It is not deployable migration SQL. The current providers share step names 0001_records and 0002_edges, with different SQL. Use an appended, coordinated migration plan. Keep accepted historical migrations intact.

## Stage 1. Inspect under a consistent snapshot

Project legacy SyncBook, SyncEntry, SyncDevice and SyncRecordVersion by indexed Book scope. Treat indexed Book ID, row ID and JSON Book fields as separate evidence. Record provider, source schema version, backup identity, Book generation and source row counts/digests. Enumerate historical Book ownership and membership using the [snapshot boundary](membership-snapshot.md).

Accept only source evidence that proves its interpretation. Parse numeric legacy JSON sequence lexemes as exact nonnegative integer tokens, using checked range handling from the [wire codec](protocol-v2.md), and accept a legacy digit string only if its documented source format guarantees the same semantic meaning. Do not pass through a floating-point representation. Require entry sequence greater than zero; require contiguous 1..Book high-water. Refuse duplicate logical entry IDs, duplicate/conflicting sequences, malformed fields or envelope bytes, missing dependent subjects/devices where required, mismatched Book boundaries and uncertain provenance. Keep immutable original legacy material separately readable under authorized recovery.

## Stage 2. Stage new tables without changing traffic

Track staged generation and checkpoints idempotently. Import immutable entry bytes only through a qualified legacy envelope verifier. Historical entries lacking evidence of v2 claim framing or signed metadata may support qualified read compatibility, but may not become v2 replay proof. Do not fabricate batch receipts, immutable v2 fingerprints or device authorizations. Mark legacy entries explicitly; exact replay into an existing legacy identity must return a typed reconciliation refusal unless independently authenticated evidence proves immutable equality. A client that cannot interpret legacy ciphertext must recover through the authorized migration profile before v2 activation.

Stage membership snapshots and authority revisions separately. Initial revisions are migration-generated only for verified current state. Never claim that a migrated revision describes earlier authority. Stage Book high-water only when all staged entries through it are verified, along with revision and device associations. Audit quarantine and reasons without disclosing sensitive content in public diagnostics.

## Stage 3. Fence and activate per Book

Pause legacy writers, including any old process that can bypass the new provider fence. Under the production authority fence compare source watermark, immutable row/digest evidence and authority generation to the staged snapshot. Invalidate/rebuild the stage if the source changed. Commit the selected generation and verified compatibility state atomically. After activation route admitted writes through a single transaction and disable old mutators for that Book. Gate readiness independently for each deployment and Book. A rollback before first v2 commit may select the preserved legacy generation after verification. After v2 commits, recover forward or restore a consistent generation containing confirmed receipts; never route clients back to a legacy copy missing committed operations. Keep recovery gated until receipt, sequence and authority evidence verify together.

## Provider integration

Use a migration mutex/advisory fence with a stable per-database or schema identity, and recheck state under that fence. Separate verified fresh store from absent/ambiguous metadata on a populated database. Verify mode does not initialize metadata. Step history and the schema change commit together. Release owner approves migration identifiers after reconciling other pending database work. Recovery follows the [transaction contract](store-contract.md). The approved envelope provider, existing deployment data inspection, exact migration registration and real-engine rollback/restart tests remain prerequisites.

## Acceptance

Exercise zero-row Book, exact values above the binary64 precision boundary, ambiguous provenance, duplicate/missing sequence, high-water mismatch, invalid Book identity, change while staging, fail before activation commit, fail after activation commit acknowledgement loss, legacy writer exclusion and restore after a confirmed v2 write. The [migration intake vectors](migration-v2-vectors.json) define static classification examples. These fixtures exercise the design rules only.
