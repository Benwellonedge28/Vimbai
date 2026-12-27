# sqlite.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

An entry is refused in the same step that would write it when its day is in a closed period.

| Rule | Where it is tested |
| --- | --- |
| A closed period from day to day holds back an entry inside it and no other | `check_closure_before_append` in `rust/crates/adapters/database/tests/journal_append.rs` |

**Contract:** TRUST6-021 · **Owner lane:** Database adapter · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/sqlite.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Qualify transactional/durable mode before opening, use typed parameters and commit effect plus receipt coherently.

## Boundary and compatibility

The adapter enforces approved scoped persistence and conditional barriers. It cannot mint authority, decide accounting policy, or author a financial effect independently. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

DatabaseBusy returns bounded refusal without weakening durability. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-021-A1

Fault under supported profile yields old coherent or verified new coherent state, never half-effect. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 110 readiness rider: Prove single-artifact SQLite readiness

[Review scope](../../../../../review/BATCH-110-BACKUP-RECOVERY-PACKET.md). Existing design and scoped repository observations reconciled in this backup and recovery packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `fd83971653468fadd2b54735ceae46cbc43b24cd`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Isolated SQLite publisher

**Typed input and preconditions:** Candidate file identity, sealed cut, expected schema, required rows and verification budget; pinned isolated step checks integrity, WAL checkpoint and DELETE mode..

**Required result:** Require no dependent WAL sidecar, close file, independently open exact bytes at isolated location and replay named owner comparisons before qualifying artifact.

**Failure/no-effect boundary:** Integrity_check alone does not prove exact data or archive completeness. A busy checkpoint never yields qualified output.

**Acceptance cases (NotRun):**

- B110-02-A: Busy checkpoint produces no published candidate.
- B110-02-B: Archived fixture reopens without sidecars and all expected exact account and journal line identities remain.


## SQLite standalone recovery and independent reopen

### Ownership

This file owns SQLite recovery qualification and required WAL context.

### Does not own

This file does not own promoting device write authority or certifying other providers.

### Invariants

Legacy isolated finalization checks integrity, checkpoint busy result and change to DELETE journaling. Qualified publication additionally captures expected scoped terminal receipts and independently reopens the resulting standalone file. Missing required WAL context, still-pinned readers or a stale snapshot stops promotion; finalization is not writer activation.

### Integration

~~~text
Isolated restored SQLite file and expected snapshot cut
   ↓
SQLite standalone recovery and independent reopen
   ↓
Recovery controller and authorized readers
~~~

### Scalability

Keep workload isolated and bound checkpoint waits; blocked completion remains resumable.

### Determinism

Pin restored generation and last committed receipt before cursor restart or archive publication.

### Resource safety

Never run recovery finalization on the active user writer store, and preserve original backup artifacts.

### Errors

WalRequired, CheckpointBusy, ScopedReopenMismatch.

### Serialization

Database generation, journal mode, checkpoint completion, exact scoped reopened terminal receipt.

### Testing

**Proposed; NotRun.** Required committed data exists only in WAL. Do not publish the standalone file until checkpoint plus independent reopen verifies expected records.

---

## Reconciled contract: rust/crates/adapters/database/src/sqlite.rs

> Merged unchanged from the former design overlay. The source has changed since it was written, so check its statements about existing behaviour against the code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## rust/crates/adapters/database/src/sqlite.rs

Status: D2 candidate; unclaimed local design draft. Target D4.

Source: `0801fdb6807c99f985a6a8ace878cf9de42345c6` / `fd6b34543750211172e7f5c7af79fb2154035619`. Review scope: transaction-related matching lines only, not full file. Proposed interfaces are not existing APIs.

### Evidence and ownership
SqliteGraph holds Mutex<Connection>; Graph capabilities report transactions true. Observed transaction blocks for migration, parent/child ledger insertion, edge creation and deletion. This proves local transaction usage, not a general authentication transaction API. Own SQLite persistence and error mapping; domain invariants remain in domain services.

### Proposed transaction integration
Canonical Graph contract must expose a scoped atomic operation, not a nested call through methods that reacquire the same mutex. Acquire connection once, begin transaction, check operation receipt and expected policy/membership revisions, consume challenge with conditional update, insert session or ledger mutation and audit outbox, commit, then return receipt. On mismatch roll back. Use unique constraints for operation identity and replay watermark; schema names deferred to migrations audit. No external I/O while holding write lock. Configure busy deadline and cancellation; retry only whole idempotent operation, with bounded backoff. Distinguish conflict, busy, disk full, corruption, unavailable and uncertain commit. Resolve uncertain outcome by durable receipt after reopening. Do not treat mutex poisoning as permission to reset state.

### Offline and resilience
Local deployment owns keys and clock policy. Backup via consistent SQLite snapshot, including required journal state; restore checks integrity and revocation continuity before serving. Migration must be transactional and versioned; destructive rollback requires verified backup. Per-deployment budgets govern connections, storage and work, not fixed Book ceilings. Safe Rust first-party code; SQLite FFI boundary audited separately.

### Acceptance
Q1 crash between parent and child leaves neither committed. Q2 concurrent challenge redemption yields one receipt. Q3 membership revision conflict rolls back. Q4 disk-full during audit leaves no mutation. Q5 busy deadline returns retryable failure. Q6 uncertain commit resolved without duplication. Q7 migration failure preserves prior schema. Q8 restore cannot resurrect revoked session. Q9 no recursive mutex deadlock. Q10 offline and server conformance share same invariant corpus. Full file and Graph/migrations review required before D3.
### Batch 385 — SQLite transaction and scope reconciliation
Evidence: commit 0801fdb6807c99f985a6a8ace878cf9de42345c6, blob fd6b34543750211172e7f5c7af79fb2154035619, characters 1–24000 of 35318. D2 candidate; proposed contracts, not implemented.

#### Ownership and schema
SQLite implements the database adapter contract, not authorization policy or accounting semantics. Proposed record key is (deployment, scope class, scope ID, kind, record ID), with non-null canonical scope encoding even for platform records. Edges reference both complete endpoint keys via foreign keys; permitted cross-scope relationships require explicit registered relationship policy. Migrate existing bare IDs by resolving both endpoints against the kind registry and ownership evidence; quarantine ambiguous edges, never guess. Preserve original IDs and financial digests. Verify foreign-key enforcement per connection. The current schema uses (kind,id) and bare edge IDs, so enabling foreign_keys alone cannot enforce these relationships.

#### Open and migration
Accept validated immutable deployment configuration with path, durability class, busy budget and schema mode. Verify effective journal mode, foreign_keys and synchronous settings; persistent production mode must meet declared durability, while memory mode is explicitly ephemeral. Refuse unsupported configuration rather than silently downgrade. Protect database, WAL, shared-memory and backup files under deployment filesystem policy; encryption at rest requires verified provider, not a claim based on SQLite alone. Use an exclusive migration fence, read version under fence, validate history and checksums, apply DDL plus history in one transaction. Current rollback commits DDL before version changes and indexes schema with unchecked version; reject invalid versions, prohibit destructive production rollback without verified recovery plan. Verify mode must not mutate schema. Recover from interrupted migration by checking committed history and invariants before readiness.

#### Transaction protocol
Use the existing proposed ValidatedMutationPlan and CommitReceipt contracts. Begin write transaction before reading mutable authorization, record revisions or chain head; acquire writer reservation with configured contention deadline. Validate grant, period, expected revision, lifecycle, registered kinds and all endpoints. Insert parent, ownership edge, children, account edges, audit, sequence and receipt in the same transaction. Reject unknown posting side and missing required account; do not infer credit from any non-debit string. Current store_create writes record and edge separately; replace with atomic unit. Commit only after all invariants pass. On busy before commit, roll back and retry only within budget with revalidation; on ambiguous outcome resolve durable operation receipt. Never synthesize success from input JSON. Keep locks local and avoid network or user callbacks while held. Separate create (duplicate conflicts), authorized restore (staged immutable evidence), and sync (revision and causal conflict checks); current platform insert_replacing conflates these. Identical replay returns original receipt, differing digest conflicts. Updates use scoped key and expected revision in SQL predicate, check affected count, reject protected fields and posted records. Deletes require lifecycle permission and remove only edges referencing exact deleted key, atomically; absent record must not remove edges. No read-before-delete race.

#### Read and resource contracts
Use a read transaction for parent and child queries and pin snapshot across pagination via adapter cursor contract. A process mutex does not prevent writes from another connection. Validate all parent, child and account endpoint scopes in joins, including parent in store_lines_for_account. Return typed validated projections; malformed JSON or missing required fields is corruption, not empty data. Stable order uses durable sequence plus complete key; checked page sizes and configured memory budget, no unchecked usize-to-i64 casts. Replace unbounded all_edges and arbitrary cross-Book lookup with grant-bound paginated snapshot export. Scope and projection are enforced in SQL and validated at decoding. Avoid N+1 reads where indexed batched joins suffice. Redact database error detail from external diagnostics; preserve protected operational evidence. Use Safe Rust first-party code; rusqlite native SQLite dependency remains an explicit audited boundary.

#### Acceptance criteria (not executed)
1. Failure between record and edge writes leaves neither visible.
2. Unknown posting side aborts all writes.
3. Missing required account aborts all writes.
4. Duplicate ordinary platform create cannot replace credentials.
5. Restore and sync cannot enter ordinary create path.
6. Concurrent independent connections updating one revision yield one success.
7. Absent deletion leaves all edges unchanged.
8. Same bare ID in different kinds cannot delete unrelated edges.
9. Cross-Book parent/line/account join is rejected.
10. Parent and children read from one coherent snapshot under concurrent writes.
11. Migration interruption preserves matching schema and history.
12. Invalid schema version returns typed error without panic.
13. Verify-only open performs no schema mutation.
14. Unsupported WAL or durability configuration fails readiness.
15. Memory backend cannot advertise persistent durability.
16. Busy budget exhaustion leaves no partial writes.
17. Lost commit acknowledgement resolves original receipt after reopen.
18. Export without scoped grant fails; authorized export has deterministic continuation.
19. Ambiguous legacy edge migration quarantines evidence without changing ledger digests.
20. External diagnostics omit SQL payloads and credentials.

Freeze blocked by remaining SQLite characters 24001–35318, PostgreSQL parity, consumer and nested instruction reconciliation, lockfile audit, historical Batch 368 manifest discrepancy and real-engine conformance.


### Batch 386 — SQLite connection, shared operations and query parity

#### 14.1 Document identity

**Work package** SQLite connection, shared operations and query parity · P8, P3

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/adapters/database/src/sqlite.rs` · **Design path** `rust/crates/adapters/database/src/sqlite.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `fd6b34543750211172e7f5c7af79fb2154035619` · **Review** complete

**Authority and responsible component** Database adapter. ADR-007 and ADR-011 govern storage and schema. ADR-002 governs posting integrity.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

#### 14.2 Purpose and scope

Own device-local SQL execution and consistency behind the database semantic contract. The Batch 385 mutation plan remains the basis for exclusive scoped writes. This supplement supersedes its partial-read statement and adds concrete shared-row, removal and ordering rules.

#### 14.3 Existing implementation

Full file inspected. `shared_where` and `shared_everywhere` stringify filter values before `json_extract` comparison and use `i64::MAX as usize`. Shared update uses a mutex around read and update, with no revision check or cross-connection fence. `remove_record` rolls back on a miss but `store_remove_platform` still deletes bare-ID edges even when no record is removed. `children_of` sorts JSON line number then wall-clock sequence. `account_id` chooses one matching number without checking multiplicity. `properties` synthesizes an empty map for a non-object. `store_create` performs record and edge writes outside one explicit transaction.

#### 14.4 Architectural design

Run each write plan on one reserved SQLite transaction. Resolve receipt, compare protected revisions and use the canonical typed scope in every query predicate. Grant access through the shared, platform or Book interface appropriate for the operation. Treat platform security state as deployment-scoped. Require migration/verify configuration at initialization and a consistent read snapshot for multi-step joins.

#### 14.5 Directory and file structure

Keep schema SQL and provider details in `sqlite.rs`, migration planning in `migrations.rs`, record descriptors at the database facade, and legacy conversion in the provider-private read path. Use existing SQLite integration harness and common conformance corpus.

#### 14.6 File-level specifications

`open` should consume validated configuration, confirm the effective persistent profile and return readiness evidence. `owned`, `listed`, `listed_after`, `find_by` and `matching_by` must accept registered query shapes with normalized parameters. `remove_record` uses a complete affected key and revision. `children_of` and `account_id` project typed scoped keys and ordinal, enforcing required cardinality. Replace `properties` use in authoritative paths with a fallible decoder. Bounded owned results are returned after cleanup of connection guards.

#### 14.7 Behavioural contracts

Use immediate writer reservation before reading mutable preconditions. A miss performs zero edge writes. Update records by scope, kind, key and expected revision and require a single changed row. Read parent and children in one transaction or statement. A read over multiple pages carries a bounded snapshot or frozen generation. Treat a required account lookup with several candidates as corruption. A write failure resolves its receipt before reattempt when the commit acknowledgement is unclear.

#### 14.8 Data contracts

Persist normalized scalar type and value per registered projection. Compare decimal and integer values using exact representations. Distinguish text digits from numeric fields. Replace maximum-integer limits and unchecked casts with explicit checked page budgets. Order children by verified typed ordinal and then complete key, and use durable sequences for posting order. Legacy ID-ordered discovery remains a separate comparator with bytewise ordering and explicit scope.

#### 14.9 Financial invariants

Exact decimal strings and currency identity survive decoding and round trips. Missing inputs, malformed lines and duplicate required account keys abort a financial mutation. The backend does not implement balancing, exchange or rounding policy. Persist required edges and evidence in the same posting transaction.

#### 14.10 Error handling

Map constraint violations by named invariant and scope. Return contention/cancellation separately from uncertain commit, damage, schema mismatch and denied operation. Abort and retain the last committed generation on interrupted migration. Hash-approved evidence capture excludes database paths and payload values from public errors.

#### 14.11 Integration

`local-runtime/src/main.rs` and API server `records.rs` normally open the local store. Store-move selects SQLite explicitly. Sync and identity use views of the shared Graph. Bind feature requirements at startup. Release admission before waiting on retries, and close connections on owned blocking workers.

#### 14.12 Migration

Preserve shipped numbered steps. Stage scoped endpoint keys and validate each edge against ownership and type. Quarantine ambiguous edges and duplicate account numbers pending documented resolution. Verify stored exact amounts and financial evidence before activation. Verify-only must perform zero persistent SQL mutations including metadata and journal reconfiguration.

#### 14.13 Security and privacy

Use filesystem or provider-backed encryption under deployment keys where configured. Keep WAL, SHM, backups and temporary state under the same deployment policy. Verify foreign keys for every connection, separate authenticated projection from raw JSON and restrict cross-Book lookup to authorized registered operations. Bundled SQLite via rusqlite is the native boundary.

#### 14.14 Resource management

Use bounded admission, busy deadline, cancellation and row/byte budgets. Track writer contention, read duration, WAL growth and disk reserve per deployment. Enforce short read lifetime or export from a dedicated consistent backup. The existing five-second timeout is a legacy operational default, not a Book ceiling.

#### 14.15 Implementation sequence

Pin scoped schema and query semantics → implement verified open and migration fence → implement write plan/receipt and read projections → switch consumers → verify restart, backup and cross-engine parity.

#### 14.16 Verification

Plan `absent_platform_delete_keeps_edges`, `shared_update_compares_revision_across_connections`, `filters_preserve_type_and_null`, `children_use_numeric_ordinal_then_key`, `verify_open_is_nonmutating`, `restart_resolves_commit_acknowledgement`, `duplicate_account_refuses_posting` and `device_recovery_keeps_revocation_watermark`. Exercise disk-full, cancellation and independent connections. Fuzz payload projections and test oversized page budgets.

#### 14.17 Acceptance criteria

D4 requires approved grant, exact filter contract, migration mapping and complete consumer reconciliation. Implementation requires deterministic parity and precise no-write outcomes. Operations require verified persistent journalling, interruption recovery and offline restore evidence on supported device filesystems.

#### 14.18 Outstanding decisions

Remaining review covers grants, database-wide consumer inventory, trusted sequence policy, native build provenance and evidence from genuine fault fixtures. No runtime tests or freeze.


### Batch 390 — Sqlite sync migration and protected authority projection

#### 14.1 Document identity

**Work package** Sqlite sync migration and protected authority projection · P2, P8 and P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/adapters/database/src/sqlite.rs` · **Design path** `rust/crates/adapters/database/src/sqlite.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `fd6b34543750211172e7f5c7af79fb2154035619` · **Review** Schema steps, WAL opening, verify/apply sequence and rollback inspected.

**Authority and responsible component** Provider owns consistency, scope-qualified SQL and atomic write/activation. Batch 390 documents a design candidate.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

#### 14.2 Purpose and scope

Add provider support for the qualified membership snapshot and sync v2 staging, durable transaction and verification.

#### 14.3 Existing implementation

Open negotiates WAL and enables foreign keys. apply initializes schema_version before decide. Rollback commits DDL before version bookkeeping.

#### 14.4 Architectural design

Use a consistent snapshot and a fenced migration coordinator. Protect existing schema and isolate shadow stages by generation. Verify and apply use separate startup code paths.

#### 14.5 Directory and file structure

Provider module owns scoped SQL and provider-neutral adapter implementation. migrations.rs owns pure planning. Sync DDL, migration, receipt and membership contracts define exact scope.

#### 14.6 File-level specifications

Add a strict schema observation probe, qualified snapshot projection, staged migration apply and semantic transaction port. Expose only validated observations and durable outcomes.

#### 14.7 Behavioural contracts

Probe metadata plus minimum shape without writes. When apply is authorized, acquire migration fence and reprobe, then apply a new step with metadata atomically. Scope data mutations by generation and enforce receipt/authority contract.

#### 14.8 Data contracts

Keep current schema hashes intact. Stage qualified keys and checked integer sequences. An invalid legacy row never becomes a current grant or fabricated receipt.

#### 14.9 Financial invariants

Backfill preserves order, identities and original evidence. Refuse an unexplained gap, duplicate or ambiguous outcome and preserve the original generation.

#### 14.10 Error handling

Classify unavailable, invalid metadata, schema ahead, behind in verify, stale version, migration interrupted and commit unknown distinctly. Fail closed.

#### 14.11 Integration

Integrate startup and conformance with identity, tenancy, offline sync and writer fencing; do not add a circular platform dependency.

#### 14.12 Migration

Add after existing steps. Isolate staged tables, verify source and generation, activate atomically and keep approved backup. No legacy write routing after v2 commits.

#### 14.13 Security and privacy

A verify-only startup must not mutate schema or journal mode. For protected write transactions verify FK and profile settings and obtain connections under agreed writer authority.

#### 14.14 Resource management

Use bounded scans, indexed pages, typed binds, scoped connection deadlines and provider leases. No deployment hardcoded record ceiling.

#### 14.15 Implementation sequence

Review shared strict planner and schema → implement source probe → stage qualified new tables → verify backfill and active marker → qualify authority/receipt behavior.

#### 14.16 Verification

Run persistent SQLite fixtures with separate connections, a simulated lock owner, and interruption during migration metadata commit.

#### 14.17 Acceptance criteria

D4 needs complete approved DDL, strict provider probe, protected operation ordering, verified downtime strategy and actual conformance evidence.

#### 14.18 Outstanding decisions

Product provider tests have not run. The DDL specimen is not registered in a migration.


### Batch 398 — SQLite protected key ordering

#### 14.1 Document identity

**Work package** SQLite protected key ordering · P8 and P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/adapters/database/src/sqlite.rs` · **Design path** `rust/crates/adapters/database/src/sqlite.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `fd6b34543750211172e7f5c7af79fb2154035619` · **Review** Connection configuration, migration transaction and generic scoped writers inspected.

**Authority and responsible component** SQLite adapter owns ordering on the authoritative database file under the shared protected store contract.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

#### 14.2 Purpose and scope

Implement the shared key gate in the qualified SQLite writer domain. Cover push, bounded pull, receipt lookup and coordinated revocation.

#### 14.3 Existing implementation

SqliteGraph holds a Mutex<Connection>. File open requests WAL and configures a busy timeout and foreign keys. Generic operations use connection.transaction(). The mutex only protects its own connection and the file may be opened independently. Existing test coverage does not establish the proposed key/receipt contract.

#### 14.4 Architectural design

On the file authoritative for both fences and receipts, qualify WAL, foreign keys, required durability and one coherent writer domain. Use an explicit rusqlite immediate transaction for every protected operation and key publication, including an operation that only returns a receipt. An ordinary WAL read may see an older snapshot. Cite [SQLite isolation](https://www.sqlite.org/isolation.html) and [transaction mode](https://www.sqlite.org/lang_transaction.html).

#### 14.5 Directory and file structure

Reuse sqlite.rs and the existing migrations and sqlite_store.rs test harness. The schema follows the shared protected key specimen, with typed INTEGER and BLOB bindings and exact binary identifier agreement. Keep generic storage and ordinary reports on their existing paths.

#### 14.6 File-level specifications

Start with `transaction_with_behavior(TransactionBehavior::Immediate)` before any definitive read. Use one connection and transaction from policy/key lookup through result commit. Read exact key and row types, evaluate the shared selector, acquire remaining authority logically in the documented order, and run the protected operation or fail. For a receipt or pull, assemble page and matching cursor or receipt from the qualified snapshot into a bounded in-memory result, commit, then return the result. A separate preflight read never substitutes for this transaction.

#### 14.7 Behavioural contracts

BEGIN contention yields a known-unstarted outcome. Retry fresh only under the configured deadline, with fresh time and authority. Roll back on definitive denial or errors before commit. If commit outcome is uncertain do not rerun a write. Resolve through the same scoped batch receipt. A revoker holding the writer excludes every competing protected command across connections. Avoid any external calls while the writer is held.

#### 14.8 Data contracts

Bind i64 times and revision as INTEGER, key digest as 32-byte BLOB and identifiers with exact comparison. Reject storage-class or shape mismatches even when SQLite accepted the row. File recovery must prove acknowledged key, session and receipt state together. Do not put the fence in a separate sidecar.

#### 14.9 Financial invariants

Use the shared authorization gate and atomic receipt/sequence/effects. A rolled-back revocation or sync write publishes no state. No authorization path changes posted amounts.

#### 14.10 Error handling

Differentiate busy before start from constraint, corruption and an unknown commit. Roll back typed failures, retire unusable connections and mask sensitive context. Denied receipt access returns no data. Capture outcome classes for diagnostics.

#### 14.11 Integration

Run across independent database connections. Keep current-time and deadlines injected. Check actual journal mode, foreign key and synchronous profile when qualifying each connection. Treat an in-memory or alternate file provider as unqualified for durable protected operations without a separately proven profile.

#### 14.12 Migration

Stage additive tables with existing migration decision logic. Verify schema version, existing receipt preservation, WAL-aware backup/recovery and proof of revocation continuity before activation. Disable protected operations on restore until authority is reconciled.

#### 14.13 Security and privacy

Treat other handle/process access to the authoritative file and use of unqualified mutators as part of the threat boundary. Keep file and backup permissions deployment-controlled. Unscoped legacy writes cannot manage these fences.

#### 14.14 Resource management

The writer is file-wide. Bound waiting, result bytes and transaction size and keep critical sections short. Track file contention per deployment. Resource failure returns a retryable class only for known non-commit outcomes.

#### 14.15 Implementation sequence

Qualify single-writer configuration, implement immediate gate, run cross-connection and migration tests, then verify deployed power-loss and restoration behavior.

#### 14.16 Verification

Plan sqlite_revoke_blocks_other_connection, sqlite_receipt_read_orders_with_revoke, sqlite_historical_wal_read_is_not_authority and sqlite_reopen_preserves_revocation. Include actual bundled SQLite tests for all outcomes and fault-injected commit handling.

#### 14.17 Acceptance criteria

Validate wait/deny ordering and immutable receipts with independent file connections. Product D4 additionally requires connected migration, issuer and authority publication contracts. Production qualification requires declared durability and recovery tests.

#### 14.18 Outstanding decisions

Default timeout and synchronous qualification, deployment file ownership and provider migration approval remain open.
