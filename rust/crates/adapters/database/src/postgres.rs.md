# postgres.rs design contract

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The store on a PostgreSQL server.

| Rule | Where it is tested |
| --- | --- |
| A closed period from day to day holds back an entry inside it and no other | `check_closure_before_append` in `rust/crates/adapters/database/tests/journal_append.rs` |
| The lines of a whole journal are read in one question to the server, not one for every entry | `every_entry_is_read_with_its_own_lines` |

**Contract:** TRUST6-015 · **Owner lane:** Database adapter · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/postgres.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind scope, configured isolation, operation identity and transactional effect receipt.

## Boundary and compatibility

The adapter enforces approved scoped persistence and conditional barriers. It cannot mint authority, decide accounting policy, or author a financial effect independently. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

DatabaseCommitUnknown must resolve original operation, not infer rollback from timeout. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-015-A1

Terminate connection after possible commit and query original result; no second effect. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 110 readiness rider: Distinguish qualified database durability from replica or full-service claims

[Review scope](../../../../../review/BATCH-110-BACKUP-RECOVERY-PACKET.md). Existing design and scoped repository observations reconciled in this backup and recovery packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `f6889961ae362d18ca6669df8e1becf51a028f6b`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Postgres store implements transactions and Book scope

**Typed input and preconditions:** Dataset cut, database identity, provider/schema revision and observed deployment prerequisites; pinned implementation has transactional ledger records and Book-scoped locks..

**Required result:** Qualify Postgres effect and snapshot with independent exact semantic reads; derive cross-Book isolation in fixtures while holding original scope.

**Failure/no-effect boundary:** A valid transaction does not prove replication or full estate recovery; no inference across providers.

**Acceptance cases (NotRun):**

- B110-03-A: Concurrent synthetic writes in two Books preserve each expected sequence independently.
- B110-03-B: Ledger rows verified but one required non-ledger state unavailable: full-service recovery remains uncertified.


## Postgres active leases versus idle retention

### Ownership

This file owns pool admission, epoch-bound client reuse and retirement.

### Does not own

This file does not own financial permissions or atomicity proof from a healthy socket.

### Invariants

Legacy connect sets capacity and with manages reusable clients. A qualified pool counts in-flight acquisition plus active leases separately from idle retained clients. On generation rotation do not serve new requests with old leases; reject or drain across explicit policy. Discard clients with unresolved transaction state instead of placing them in idle pool.

### Integration

~~~text
Provider generation and scoped lease requests
   ↓
Postgres active leases versus idle retention
   ↓
Storage operations and resource monitoring
~~~

### Scalability

Use independent active and idle capacities, bounded waits and exact release accounting; a quota is not a semantic record limit.

### Determinism

Pin leases to store/epoch and original operation; cleanup releases exactly once regardless of cancellation order.

### Resource safety

Sanitize provider errors and keep tainted clients out of the reusable set.

### Errors

PoolBusy, StalePoolEpoch, ClientStateUnknown.

### Serialization

Generation and lease IDs, active/idle counts, acquisition disposition and safe error taxonomy.

### Testing

**Proposed; NotRun.** With two active slots and one idle quota, third request cannot open a client until an active slot releases; epoch rotation prevents reuse of an older idle client.

---

## Reconciled contract: rust/crates/adapters/database/src/postgres.rs

> Merged unchanged from the former design overlay. It names no source revision, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## rust/crates/adapters/database/src/postgres.rs

Status: D2 candidate; unclaimed local design draft. Target D4.

Source: `0801fdb6807c99f985a6a8ace878cf9de42345c6` / `d47422db9f1fe0c7a18889abfee15144dcd3662e`. Review scope: transaction-related matching lines only, not full file. Proposed interfaces are not existing APIs.

### Evidence and ownership
PostgresGraph uses Mutex<Vec<Client>> pool and with helper; observed transaction blocks for record plus edge, ledger parent/children, deletes and migration steps. Graph capabilities report transactions true. Existing comment indicates unhealthy connections are not returned to pool. No proof yet of authentication atomicity or isolation level. Own PostgreSQL implementation of canonical Graph transaction contract, not identity or ledger rules.

### Proposed transaction integration
Checkout one connection under configurable pool budget; release pool lock before network I/O. Begin transaction at isolation level sufficient for invariant (serializable or explicit revision locks with proven equivalent semantics). Use parameterized SQL and unique scoped keys. Check receipt, membership/policy revision, challenge state and expected record revision; apply conditional changes; append audit outbox and receipt; commit. Use deterministic lock order across scoped resources. Serialization/deadlock retries restart whole transaction only, bounded by deadline and idempotency identity. On lost commit acknowledgement query receipt on authoritative primary; never assume rollback. Broken connections discarded; cancellation and timeout must not return an open transaction to pool. Distinguish retryable conflict, unavailable, invalid input, integrity violation and uncertain commit; sanitize diagnostics.

### Resilience and migration
Tenant-aware resource budgets and backpressure; no fixed business ceilings. Replicas may serve explicitly stale reports but never authorize mutation from stale membership. Failover requires fencing and verified commit continuity; backup/restore tests include audit and replay state. Migrations serialize across processes, commit schema version with change, refuse incompatible versions. Safe Rust first-party code, driver/TLS dependencies separately reviewed.

### Acceptance
P1 concurrent replay consumes once. P2 authorization revocation serializes with mutation. P3 deadlock retry produces one receipt. P4 lost commit response resolves via receipt. P5 failed connection never reused with open transaction. P6 tenant load cannot monopolize configured pool. P7 audit insertion failure rolls back. P8 replica lag cannot authorize mutation. P9 concurrent migrations converge or refuse. P10 failover preserves committed ledger and replay evidence. Full source, schema and Graph contract review required before D3.

### Batch 386 — PostgreSQL isolation, concurrency and commit recovery

#### 14.1 Document identity

**Work package** PostgreSQL isolation, concurrency and commit recovery · P8, P3

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/adapters/database/src/postgres.rs` · **Design path** `rust/crates/adapters/database/src/postgres.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `d47422db9f1fe0c7a18889abfee15144dcd3662e` · **Review** complete

**Authority and responsible component** Database adapter. ADR-007 and ADR-011 govern storage and schema. ADR-002 governs posting integrity.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

#### 14.2 Purpose and scope

Own hosted or sovereign PostgreSQL storage, DB connection lifecycle and PostgreSQL durability evidence. The database façade owns semantic behavioral parity with SQLite. Domain and ledger code remain the authorities on what may post.

#### 14.3 Existing implementation

`connect` clamps capacity; `from_env` defaults pool setting to eight and uses NoTls. `connection` opens a client when no usable idle client is held; `with` starts and joins a thread for each operation. Capacity limits only retained idle connections. `store_create` groups the insert and owner link, and `store_create_with_children` uses one transaction, but there is no Book-level lock statement in this file. Shared, Book and platform update paths read and write without compare-and-swap. `children_of` orders by wall-time `seq`; account lookup orders candidates by created time and seq. Schema checks search tables by name and `migrate` initializes metadata before checking mode. Platform write uses an upsert; removal and relationship reads use bare IDs. `fault` exposes the source chain as text.

#### 14.4 Architectural design

Use a deployment-scoped DB pool behind bounded blocking execution and an explicit trusted transport profile. Grant construction stays above this driver. Establish one write lock order covering authorization fences and target aggregate revisions. Keep schema state, application principal and migration principal separate. Use one scoped snapshot for coherent relationship projections.

#### 14.5 Directory and file structure

Extend `postgres.rs` provider internals. Keep DDL steps named in lockstep with SQLite and migration policy in `migrations.rs`. Application readiness comes from `choose.rs` and API boot. Use `tests/postgres_store.rs` and shared conformance for SQL and restart evidence.

#### 14.6 File-level specifications

Proposed provider internals include `checkout(deadline) -> Result<Lease, StoreError>`, `execute_plan(&mut Client, &ValidatedMutationPlan) -> Result<CommitReceipt, CommitFailure>`, and `resolve_receipt(&mut Client, &CommitLookupGrant, &OperationId)`. Choose and publish explicit schema name and role capabilities. Use a validated migration metadata singleton or keyed history table plus step checksums. Checked DB conversions must reject overflow before executing a command.

#### 14.7 Behavioural contracts

Admit work under deployment and tenant quotas. Bound active plus idle sessions and queued work. Allocate the operation key and a per-Book chain-head row atomically at provisioning. For post and other multi-row invariants use a SERIALIZABLE transaction, lock revision and chain-head rows in canonical order, resolve duplicate operation identities, and check the latest scope/period revision. Stage records, edges, receipt and outbox, then commit. Conditional ordinary updates include scoped key/revision in SQL and verify the affected row count. Retry serialization/deadlock failures only after rollback with fresh authorization and within budget. Once commit has been sent, a transport failure triggers receipt resolution against the current fenced writer. Empty lookup on a stale replica cannot authorise replay. A coherent multi-statement read uses read-only REPEATABLE READ or one registered statement. Shut down admission and drain in-flight outcomes before closing on blocking workers.

#### 14.8 Data contracts

Composite keys and endpoint FKs include deployment, scope class/id, kind and stable record ID. Store exact amounts and currencies using canonical typed values; JSONB is a semantic projection, not a representation of signed bytes. Persist signed bytes or versioned deterministic digests separately. Sort lines by ordinal and scoped key. Use a verified transactionally incremented Book sequence for postings, and preserve per-operation receipt identity independently of list order.

#### 14.9 Financial invariants

A record, children, account relationships, audit and sequence are all visible together after commit. Missing/ambiguous required account and invalid posting side fail the transaction. Only the ledger authority validates a posting plan. Compare its chain-head input and Book/period revision within the write fence.

#### 14.10 Error handling

Return bounded admission timeout, configuration fault, stale revision, durable uniqueness conflict, corruption, rollback-safe retry and receipt-resolution status distinctly. Classify SQL states and preserve protected diagnostics by correlation ID. Transport and worker failures must mark potentially committed operations unresolved. Return public diagnostics without DSN, queried values or server error detail.

#### 14.11 Integration

Active consumers include API startup via the selected deployment store, store-move, and PostgreSQL HTTP/test harnesses. Configure TLS provider/verified identity for remote connections, use a restricted runtime role and administrative migration credentials only for migrations. Connection recycling must roll back or discard unresolved sessions. Capture effective commit/durability and replication assumptions in readiness. Promotion policy decides whether an acknowledged write survives failover.

#### 14.12 Migration

Discover the exact schema with qualified queries. Verify-only opens must make no metadata writes. Acquire a deployment/schema-wide migration fence, then verify version, source checksums and one authoritative history. Apply each new step and its metadata in one transaction. Require an approved maintenance window where binaries are incompatible. Forward restore from a verified backup for destructive changes unless a separately tested reversible release path exists. Detect rows with missing endpoints, conflicting IDs and out-of-scope shape before activation.

#### 14.13 Security and privacy

Reject unverified remote transport. A separately approved local transport profile must establish local authentication and filesystem/network controls. Set statement and lock timeouts inside the driver, qualify schema references, restrict search path, avoid bypass roles, and parameterize values. If PostgreSQL row-level policies are used, test them under the actual runtime role, with scoped SQL and adapter grants still required. Protect backup and replication secrets.

#### 14.14 Resource management

Replace per-call thread creation with bounded executor ownership and checked deadlines. Publish measurable queue wait and active/idle counts without identifiers. Use bounded result decoding and keyset pages. Test query plans with representative shape and scale. Fixed isolation choices and SQL state categories are protocol contracts; quotas derive from deployment policy.

#### 14.15 Implementation sequence

Adopt verified schema and secure connection configuration → bounded execution and lifecycle → scoped mutations and receipt recovery → coherent reads → consumer cutover → failover qualification for each advertised persistence profile.

#### 14.16 Verification

Plan `pool_never_exceeds_admitted_client_budget`, `verify_open_does_not_create_schema_objects`, `concurrent_migration_records_each_step_once`, `concurrent_post_keeps_single_chain_successor`, `parent_read_uses_coherent_snapshot`, `lost_commit_ack_resolves_on_fenced_writer`, `migration_refuses_unverified_history`, `promotion_respects_acknowledgement_policy` and `driver_errors_never_expose_credentials`. Use two independent connections and controllable transaction/failover boundaries on real test infrastructure.

#### 14.17 Acceptance criteria

D4 requires approved TLS/pool configuration, migration identity, receipt and promotion contract and consumer inventory. Acceptance requires configured client cap under load, one commit outcome per operation, deterministic read parity and zero partial state at each agreed injected fault. D7 requires production-representative restore and failover evidence for the declared deployment profile.

#### 14.18 Outstanding decisions

Select supported TLS and pool implementations via workspace provenance review, reconcile RLS policy use and settle replica promotion durability requirements per profile. No runtime tests or freeze.


### Batch 390 — Postgres sync migration and protected authority projection

#### 14.1 Document identity

**Work package** Postgres sync migration and protected authority projection · P2, P8 and P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/adapters/database/src/postgres.rs` · **Design path** `rust/crates/adapters/database/src/postgres.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `d47422db9f1fe0c7a18889abfee15144dcd3662e` · **Review** Schema steps, connection bootstrap, version probe, apply and rollback inspected.

**Authority and responsible component** Provider owns consistency, scope-qualified SQL and atomic write/activation. Batch 390 documents a design candidate.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

#### 14.2 Purpose and scope

Add provider support for the qualified membership snapshot and sync v2 staging, durable transaction and verification.

#### 14.3 Existing implementation

migrate creates and initializes schema_version before decide. version_of checks information_schema by table name, then queries an unqualified table. Step metadata and DDL share a transaction.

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

Qualify the deployment schema and verify credentials, privileges and connection context. Verify mode must not initialize schema tables. A single schema-scoped migration authority serializes apply.

#### 14.14 Resource management

Use bounded scans, indexed pages, typed binds, scoped connection deadlines and provider leases. No deployment hardcoded record ceiling.

#### 14.15 Implementation sequence

Review shared strict planner and schema → implement source probe → stage qualified new tables → verify backfill and active marker → qualify authority/receipt behavior.

#### 14.16 Verification

Run real PostgreSQL with isolated schemas and two independent connections, invalid shadow schema, skipped environment treated as unavailable, and restart after transaction boundaries.

#### 14.17 Acceptance criteria

D4 needs complete approved DDL, strict provider probe, protected operation ordering, verified downtime strategy and actual conformance evidence.

#### 14.18 Outstanding decisions

Product provider tests have not run. The DDL specimen is not registered in a migration.


### Batch 398 — PostgreSQL protected key ordering

#### 14.1 Document identity

**Work package** PostgreSQL protected key ordering · P8 and P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/adapters/database/src/postgres.rs` · **Design path** `rust/crates/adapters/database/src/postgres.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `d47422db9f1fe0c7a18889abfee15144dcd3662e` · **Review** Existing connection and worker model, Graph capability and scoped transaction entry points inspected.

**Authority and responsible component** PostgreSQL adapter owns transaction and lock discipline. Publisher and receipt readers use the shared canonical authority.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

#### 14.2 Purpose and scope

Define qualified PostgreSQL row-lock equivalents for the shared key gate. A stale read replica or a generic capability flag cannot establish readiness.

#### 14.3 Existing implementation

PostgresGraph wraps synchronous Client operations on per-operation worker threads. The idle pool capacity does not bound concurrent worker creation. Current generic operations use client.transaction(); the described scope does not bind current key state. Tests require a real server via VIMBAI_TEST_POSTGRES and can skip otherwise.

#### 14.4 Architectural design

Use one primary writer connection and explicit READ COMMITTED. Acquire rows by bound exact keys and stable order, obtaining FOR SHARE on authority rows only read by the operation, and FOR UPDATE on rows the operation will change. Publishers lock their targeted authority rows FOR UPDATE and use the same rank order. Do not use FOR KEY SHARE to protect non-key status updates. Use one targeted identity equality query per fence, no status filter and no SKIP LOCKED. Decode returned state after acquisition. [PostgreSQL row locking](https://www.postgresql.org/docs/current/explicit-locking.html#LOCKING-ROWS) and [READ COMMITTED](https://www.postgresql.org/docs/current/transaction-iso.html#XACT-READ-COMMITTED) describe the required primitives.

#### 14.5 Directory and file structure

Keep postgres.rs, existing schema migration path and tests/postgres_store.rs. Review role grants and connection budget before exposing this path. Bind BIGINT, BYTEA and text on the qualified exact-comparison schema.

#### 14.6 File-level specifications

Per key lookup the proposed statement is `SELECT key_identity, revision, issue_from, issue_until, verify_until, revoked FROM sync_protected_key_fence WHERE deployment_id=$1 AND profile_id=$2 AND key_id=$3 FOR SHARE`. Revocation first takes the matching deployment policy lock FOR SHARE, then locks the exact key FOR UPDATE and updates revoked and revision by checked compare-and-set. Profile-wide changes that affect validation use FOR UPDATE on the deployment policy before releasing new active qualification. Do not upgrade a lock: preselect the strongest mode each operation needs. Missing authority row refuses; the transaction attempts no implicit provision. Query out of the writer's typed port only.

#### 14.7 Behavioural contracts

After the authority gate, push holds write fences through commit. Receipt and pull take the required read locks and materialize bounded data before commit. A standalone receipt query must lock the Book and other authority rows in the established order. As the first subordinate lock, acquire the active generation selector and read the existing immutable receipt in that qualified generation. All publishers that can change the active generation use the same ordering. If scope appears changed while acquiring related locks, abandon and retry fresh within budget. Read values from the locked rows, not any preliminary snapshot. Never send protected bytes before successful completion. Authority publications modifying multiple rows lock sorted keys within a rank using an exact comparison.

#### 14.8 Data contracts

Require exact equality across scoped identifiers, including constraint/index semantics. In PostgreSQL use qualified deterministic byte-equality for opaque IDs across the key and corresponding FK tables. Validate BYTEA size, checked revisions and all intervals before selection. Keep row status separate from signed time and audit ordering.

#### 14.9 Financial invariants

A committed push can precede key revocation and retain immutable effects. If revocation commits first the write is rejected without sequence allocation. Passing a gate in a previous transaction cannot authorize receipt replay.

#### 14.10 Error handling

Retry fresh under deadline after confirmed transaction abort due to lock timeout, deadlock or serialization failure. Ensure rollback or discard connection before returning it to the pool. Unknown commit classification depends on whether definitive server outcome is known, not on broad fault strings. Resolve by the same stable receipt on the qualifying writer, with current authorization.

#### 14.11 Integration

Use transaction-local lock and statement budgets together with bounded worker admission. Qualify one authorized write endpoint; any failover must prove revocation, receipt and sequence continuity. Do not accept generic read replicas for these operations. Connection protection and database roles are deployment gates.

#### 14.12 Migration

Provision private schema and key publisher grants before activation. Dry-run and verify migration on populated schemas and interrupted updates. Downgrade cannot restore old authorization. Quarantine data recovered before the required evidence point.

#### 14.13 Security and privacy

Protect writer connection identity, credential handling, scope parameters and role-separated publisher rights. Do not let cached verification snapshots bypass the definitive key row. Record scoped revisions without raw bearer or private key material.

#### 14.14 Resource management

Bound workers and queued operations independently of idle connection capacity. Budget each row lock and aggregate deadline with deterministic rollback. Keep publisher, read and write locks narrowly scoped within qualified deployment.

#### 14.15 Implementation sequence

Approve publisher and schema, implement the transaction port and driver error types, then run real concurrent tests and failover qualification.

#### 14.16 Verification

Plan pg_revoke_commits_while_admission_waits, pg_receipt_share_blocks_revoker, pg_key_share_is_insufficient_for_status_update, pg_unrelated_key_fences_can_progress, pg_timeout_rolls_back_before_retry and pg_failover_preserves_acknowledged_revocation. Tests must use distinct active sessions and a wait handshake. A skipped server suite is not conformance.

#### 14.17 Acceptance criteria

Integrated D4 requires a complete issuer, schema and connection profile and reviewed transaction contracts. Real row ordering, failover and database outage tests are mandatory for production qualification.

#### 14.18 Outstanding decisions

No PostgreSQL server is available for this reference milestone. Ordered admission and publication remain D2 pending real verification and dependency decisions.
