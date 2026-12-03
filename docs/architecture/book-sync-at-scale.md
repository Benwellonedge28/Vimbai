# Sync a large Book with bounded reads and durable receipts

Source baseline `2df3a7685b1109756fad0cca4d7b648b25790bdb`. Requires the access contract in 03 and supplies the replay boundary for 05, 09 and 20.

## Existing protocol

`rust/crates/platform/offline-sync/src/sync.rs::push_entries` checks write membership and the device owner, reads existing entries, plans conflicts and then writes entries, versions and Book cursors. Its `pull_entries` loads matching Book rows, filters and sorts by sequence, then truncates to the page size. `rust/crates/platform/offline-sync/src/conflict.rs::plan` defines conflict decisions. `apps/flutter/lib/features/books/data/book_sync_service.dart` holds the device caller. `rust/apps/sync-server/tests/sync_scenarios.rs` covers the running server.

## Store and wire changes

Add a Book-scoped indexed query to the database adapter for entries after a cursor and through a selected high-water sequence. Order by sequence and use stable entry IDs for integrity checks. Read only the requested page plus one row in Postgres and SQLite. Return `next_cursor`, `has_more` and the snapshot high-water mark. Retain the existing `book_seq` field for compatible clients. The Flutter caller persists the highest sequence actually committed to local storage, then asks for later entries. Never advance to the high-water mark simply because it appears in the response. When the snapshot expires, resume from the last applied sequence with the next authorised snapshot.

Add a semantic transaction to allocate Book sequence numbers and commit operation entries, record versions, a receipt and audit event together. Use a unique Book-and-entry identity and a payload digest. A recovered retry of matching bytes returns the original effect; different bytes under the same key return a conflict. Define limits for operations and bytes per batch and give clients a smaller retryable batch size on refusal. Apply conflict resolution before writes and advance finite cursors monotonically. This protocol replicates entries and metadata; all journal posting continues through its current authority.

## Recovery, migration and errors

Add indexes and check duplicates before enforcing uniqueness. Flag inconsistent sequences rather than silently renumbering stored history. Existing clients use legacy response fields during rollout. Display a retryable pause separately from lost membership or a conflicting edit. A stopped sync leaves the unsent queue visible and recoverable.

## Acceptance tests

- `pull_drains_a_large_book_without_missing_entries_while_new_ones_arrive` uses multiple pages against both providers.
- `concurrent_push_and_crash_keep_one_receipt_and_no_partial_batch` verifies allocation and rollback.
- `the_client_advances_only_to_the_last_durably_applied_entry` covers interruption during page application.
- Done when the same workload reports rows scanned, database calls and latency on named hardware and Book sizes, and the data set converges under retries with no lost or duplicate posting.


## Batch 392 — Sync authority stamp and mutator fencing

### 14.1 Document identity

**Work package** Sync authority stamp and mutator fencing · P8, prerequisite for P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/adapters/database/src/lib.rs` · **Design path** `docs/architecture/book-sync-at-scale.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `b580d226d0d5bc4027d13eba17136b2f475035cc` · **Review** Graph semantic boundaries, shared scope, router consumers and provider transaction designs checked. Large files reviewed by relevant regions.

**Authority and responsible component** P8 database owns typed evidence and write fencing. ADR-007 and ADR-010 govern persistence and scope. The Book access work package owns decision semantics.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

### 14.2 Purpose and scope

Define the reusable authority binding for sync cursor state and compare-and-revalidate operations. Preserve one canonical sync work package at this architecture path. Existing Batch 389–391 wire, provider and lease material remain subordinate detail. This is unclaimed preparation.

### 14.3 Existing implementation

`Graph` provides generic scoped operations and transaction capability metadata but no existing v2 evidence port. `SyncBook`, `SyncMembership`, `SyncDevice` and `OrganizationMembership` provide inputs through different legacy paths. Existing sync writes use separate store calls. The Batch 391 DDL specimen has an authority_stamp field whose encoding was open.

### 14.4 Architectural design

Define a deterministic authority stamp over validated facts selected under the [Book access contract](book-access-and-navigation.md). A digest binds exact state without granting access. Current action and session verification remain prerequisites. Provider and domain mutators follow a single qualified fence contract. Changes are additive to existing interfaces.

### 14.5 Directory and file structure

`rust/crates/adapters/database/src/lib.rs` owns semantic type/port definitions. `sqlite.rs` and `postgres.rs` own scoped reads/transaction application. `rust/crates/common/src/hash.rs` owns shared SHA-256. `rust/crates/platform/tenancy/src/access.rs` owns membership selection. API handlers own request construction. Use the existing provider conformance and integration test paths. No new crate or directory.

### 14.6 File-level specifications

Isolated D4 codec proposal: `encode_stamp(input: &ValidatedSyncAuthority) -> Result<Vec<u8>, StampEncodeError>` and `stamp_digest(input: &ValidatedSyncAuthority) -> Result<String, StampEncodeError>`. The validated value holds deployment, Book, storage generation, actor, device, selected Standalone or Attached scope, and exact Book, namespace, membership, device and policy revisions. The validated revisions already satisfy the declared range. All identifiers are nonempty and already validated at the owning boundary. Construction and validation are outside the codec. Return the 64 lowercase hexadecimal characters from the existing common sha256_hex function. Provider storage converts pairs of those fixed hexadecimal digits to 32 bytes before binding its authority_stamp field. Return FieldLengthOverflow for a length that does not fit, OutputLengthOverflow for an unrepresentable total, or AllocationFailed when try_reserve_exact fails. Provider budgets are applied before entry.

### 14.7 Behavioural contracts

Encode exact ASCII domain vimbai.sync.authority.v1 followed by byte 0. Frame deployment, Book, generation, actor and device UTF-8 values in that order. A frame is a four-byte big-endian unsigned byte length followed by exact bytes. Write scope byte 0 for standalone or 1 for attached. For attached scope append the framed owning organisation ID. Then append Book, namespace, membership, device and policy revisions in that order as unsigned big-endian eight-byte integers, each in 0..=9223372036854775807. No text normalization, sorting, trailing bytes or optional field omission apart from the tagged organisation ID. Compute SHA-256 over exactly the emitted bytes. Check all fields and total size before allocation, then use try_reserve_exact for the output buffer. Iterate in constant field order. Reject length beyond u32 before calculating total, and refuse a total beyond the target Vec byte-capacity domain. No database, network, timing source or new dependency in the codec.

### 14.8 Data contracts

Inputs are typed positive-scope identifiers and nonnegative revisions supplied only from a complete verified evidence view. A revision update uses a checked increment, never deletion/recreate reset within the same authority generation. Organisation namespace revision belongs to the owning organisation; standalone namespace revision belongs to standalone authority. Miss, inactive member and invalid role cannot yield a validated authority stamp. The stamp excludes bearer token and transient request ID; each use still requires live identity and action checks. Cursor operation/version are bound by lease and separate route checks.

### 14.9 Financial invariants

The stamp binds visibility and mutation prerequisites. It cannot approve a payment or a posting. Keep ledger order, audit, immutable entry identity and durable receipt evidence separate from authority revision. Changing Book authority never rewrites earlier receipt payloads or financial history.

### 14.10 Error handling

Use exact typed codec errors and masked admission outcomes. If current revisions or generation are unavailable, refuse protected access. A stale but otherwise authorized cursor expires and resumes from locally committed position. Live receipt access reauthorizes against current policy and scope, while the historical receipt remains immutable. Treat revision exhaustion as a protected write stop until a verified continuity transition.

### 14.11 Integration

During PostgreSQL sync mutation acquire the applicable organisation authority, Book authority, device and subordinate locks in the common order. If ownership changed while obtaining locks, discard the snapshot and retry acquisition under the newly identified scope. Every relevant authority mutation must participate or activation cannot qualify. SQLite protected writer acquires write access before consuming authority. Compare verified revisions and current policy before staging domain effects. Re-evaluate action under the definitive fence and commit state and receipt together.

### 14.12 Migration

Stage validated revisions per known source generation. Preserve historic scope and revoked evidence. Reject duplicate or malformed authorities. A new generation requires verified history and receipt continuity and invalidates retained cursor authority. Bootstrapping from a stale backup must keep writes gated until acknowledged history is reconciled. Do not repurpose legacy cached role or timestamp as a trusted revision.

### 14.13 Security and privacy

Use the digest solely for binding verified state and require reauthorization independently. Do not derive secrets from it, send it as a bearer token or log raw identifiers unnecessarily. Separate exact session and route verification from durable replay outcome retrieval. Prevent retries from crossing actor, Book, device or deployment. Preserve current authority checks after restore.

### 14.14 Resource management

Validate identifier byte and allocation budgets before codec entry, checked frame and revision arithmetic, indexed lookups and scoped connection limits. The binary widths are representation choices rather than business ceilings. Define a bounded contention policy at provider integration.

### 14.15 Implementation sequence

1. Add the isolated codec and independent byte fixtures.
2. Lock down the provider read projection, typed revision ownership and every relevant mutation fence.
3. Wire stable scope resolution and cursor/receipt projection, then migrate verified authority records.
4. Qualify cross-runtime compatibility and two-provider real transactions before activation.

### 14.16 Verification

Proposed tests: authority_stamp_matches_golden_vector, framing_distinguishes_scope_and_utf8, changed_generation_invalidates_cursor, authority_fence_refuses_stale_mutation, and restore_preserves_replay_with_new_authority. Verify standalone and attached frames, exact revision boundaries, oversized length refusal and each relevant field mutation. Run separate PostgreSQL and SQLite connection barriers. Static fixtures are not product tests.

### 14.17 Acceptance criteria

The isolated codec is D4 given the fixed frame, ordering, preconditions and errors. Implementation must match the independent SHA and byte fixtures below and preserve legacy APIs. Integration requires immutable scoped receipts, exact route classification, no stale-authority writes and cross-provider evidence. Operational readiness requires approved trust profile, restored-generation fencing, source migration and authority impact review.

### 14.18 Outstanding decisions

Remainder D2. Authority row layout, deployed identity transport, concrete mutation coverage, retention and real-provider conformance remain open. These supplements change no implementation, accepted ADR or repository claim.


### Authority stamp fixtures

Fields below are ordered deployment, Book, generation, actor and device. The five revisions follow the normative order in 14.7. Fixtures use synthetic IDs. Independent SHA comparison used OpenSSL and the reference fixture used explicit hexadecimal bytes.


**Standalone fixture**

Fields `d,b,g,a,x`. Scope `standalone`. Revisions `1,2,3,4,5`.

Frame `76696d6261692e73796e632e617574686f726974792e763100000000016400000001620000000167000000016100000001780000000000000000010000000000000002000000000000000300000000000000040000000000000005`

SHA-256 `0ab3f2b1f92f6b72a449a3c8021b731e0db651dfca6410f4ddff077085a4389a`

**Attached UTF-8 fixture**

Fields `d,b,g,a,x`. Scope `α`. Revisions `1,2,3,4,9223372036854775807`.

Frame `76696d6261692e73796e632e617574686f726974792e763100000000016400000001620000000167000000016100000001780100000002ceb100000000000000010000000000000002000000000000000300000000000000047fffffffffffffff`

SHA-256 `dbfe84d20bf325c1b2b207b546c7f66dc5f5cf5f8ff58aac746aa17867f41e04`


## Batch 393 — Authority revision plan and storage writer ownership

### 14.1 Document identity

**Work package** Authority revision plan and storage writer ownership · P8, prerequisite for P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/adapters/database/src/shared.rs` · **Design path** `docs/architecture/book-sync-at-scale.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `3023366ff91ec887d2e3b67914599c8458152404` · **Review** SharedRecords create, where_eq, update and delete; provider entrypoints and authority-writing consumers reviewed where relevant.

**Authority and responsible component** The store owns revision persistence, typed access boundaries and atomic writer fences. Domain operations supply semantic changes.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

### 14.2 Purpose and scope

Specify one revision plan and shared writer contract for sync. Preserve the already documented v2 wire, receipt semantics and authority stamp. Local unclaimed design preparation.

### 14.3 Existing implementation

`SharedRecords::update` cleans and strips scope properties, then performs a generic write; it does not understand ownership transitions, sequence versus authority state, or revision-qualified mutation. The repo uses it for both Book attachment and ordinary watermark updates. The previous authority stamp spec names five revision fields. Their update mechanism has no implementation at the pinned revision.

### 14.4 Architectural design

Separate authority state from feed progress in the provider. Add a pure revision planner and protected semantic mutations. Store bounded exact revisions alongside qualified facts. Use effective field changes computed under one current authorized transaction as the planner input. Preserve planned receipts/audit and actual row effects atomically.

### 14.5 Directory and file structure

`rust/crates/adapters/database/src/lib.rs` owns common semantic types, and `shared.rs` remains the legacy facade. SQLite and PostgreSQL implement qualified facts, revision checks and fenced writes. The Book access architecture owns the effect matrix. Reuse existing provider and runtime test files. This design does not introduce a crate or a parallel documentation tree.

### 14.6 File-level specifications

Isolated additive contract: `plan_revision_delta(current: RevisionSet, changes: RevisionMask) -> Result<RevisionSet, RevisionOverflow>`. RevisionSet has Book, namespace, membership, device and policy fields in that order. Each field is a validated nonnegative i64. RevisionMask has exactly those five typed booleans. RevisionOverflow identifies the first overflowing selected field in declaration order. The planner takes verified caller input by value, returns a value and performs no writes, allocation, time access or authorization. It does not create rows or decide whether a request is allowed. New-row and past-generation reconciliation remain provider responsibilities.

### 14.7 Behavioural contracts

Read inputs in Book, namespace, membership, device and policy order. For each unselected field, retain its value. For a selected field use checked_add(1); if it fails return the typed first overflow and no result. On success all selected fields advance once and no other fields change. All-false returns the original set, including maximum values. Multiple updates to one field inside one authorized mutation collapse to its one true bit. This makes the pure function D4 independently. At the provider boundary current DB values must already be decoded; missing, malformed and stale values fail before calling.

### 14.8 Data contracts

Provider input includes an expected storage generation and the applicable verified revisions. Persist Book identity, ownership and revision apart from feed high-water. Store namespace by deployment and typed owner, membership by scope and subject, device by deployment/Book and issued identity, and policy by deployment and its actual active authority scope. Preserve distinct device progress and immutable existing receipt bytes. Exact primary keys and provider DDL remain under review.

### 14.9 Financial invariants

Revision fields are authorization evidence. Book sequence, period state and ledger hashes keep their separate meanings. Refuse on revision exhaustion without partially changing any authority fact, receipt or financial row.

### 14.10 Error handling

Return deterministic first-field overflow for checked arithmetic. For mutable provider operations distinguish invalid current authority, stale expected generation/revision, authorization refusal, lock deadline and unknown outcome. Preserve complete rollback on confirmed failure. Use authoritative receipt lookup under current rights if the commit outcome is uncertain.

### 14.11 Integration

At PostgreSQL composition, a single configured active policy fence is acquired before applicable organisation, Book, membership, device and subordinate locks. Policy reads in protected writes may share that lock only if publication conflicts with it and action is re-evaluated under the definitive fence. Use qualified deterministic key order within each category. If ownership resolves differently after acquiring locks, abandon the transaction and restart from a fresh view. SQLite writer qualification remains required. Verify every external policy or identity dependency has an enforceable freshness/consistency contract before enabling the new profile.

### 14.12 Migration

Do not stage a partial authority epoch. Audit current generic write sites and reconcile any legacy writer before activating protected operations. Use declared checked starting values only after verifying current facts and row uniqueness. On restore preserve durable replay data, fence stale writers and invalidate old authority and cursor observations.

### 14.13 Security and privacy

The generic facade must not act as a protected-write bypass. Once qualified, protect authority fields/present scope rows at the adapter boundary and use explicit semantic writes for protected operations. Reject stale evidence at both ingress or projection as applicable and again under the mutation fence. Keep telemetry scoped.

### 14.14 Resource management

The revision planner runs in constant time and space. Provider work uses indexed scope and configured deadlines with checked contention retry. No queue, pointer-width dependence or migration work enters the pure planner.

### 14.15 Implementation sequence

1. Introduce the independent checked revision planner.
2. Establish complete authority field classification and finalize authenticated semantic write port.
3. Wire and audit all mutators and migration/import paths.
4. Qualify recovery, stale evidence and rollback behavior in SQLite/PostgreSQL and all entry profiles.

### 14.16 Verification

Run fixed planner vectors for no-op, independent field changes, simultaneous changes, maximum unselected value, single overflow and deterministic first of multiple overflow. Plan provider cases generic_patch_cannot_change_authority, authority_change_and_receipt_commit_together, lease_survives_watermark_advance, and policy_publication_fences_concurrent_push. Compare real provider effects after independent connections and reopening. No product tests were executed.

### 14.17 Acceptance criteria

D4 is limited to the typed pure planner. Implementation success matches every fixed vector and contains no scope or storage logic. Integrated D4 requires exact row/port designs, approved action publication and reproducible provider tests. Production readiness requires demonstrated receipt and authorization continuity under recovery.

### 14.18 Outstanding decisions

Final row schemas, provider privilege and all mutation paths stay D2, including external action/session authority agreement. This is a proposed design, with no product code or provider migration execution.


### Revision planner design fixtures

Field order is Book, namespace, membership, device, policy. MAX is 9223372036854775807. The masks below are display notation for five typed booleans.

| Case | Current | Selection | Expected |
|---|---|---|---|
| No change | 1, 2, 3, 4, 5 | 0, 0, 0, 0, 0 | 1, 2, 3, 4, 5 |
| Membership and namespace change | 1, 2, 3, 4, 5 | 0, 1, 1, 0, 0 | 1, 3, 4, 4, 5 |
| Attachment | 1, 2, 3, 4, 5 | 1, 0, 0, 0, 0 | 2, 2, 3, 4, 5 |
| Selected maximum | 1, 2, 3, MAX, 5 | 0, 0, 1, 1, 0 | Overflow at device |
| Unused maximum | MAX, 2, 3, 4, 5 | 0, 1, 0, 0, 0 | MAX, 3, 3, 4, 5 |
| First of two overflows | 1, MAX, 3, MAX, 5 | 0, 1, 0, 1, 0 | Overflow at namespace |
| All advance | 1, 2, 3, 4, 5 | 1, 1, 1, 1, 1 | 2, 3, 4, 5, 6 |


## Batch 394 — Qualified authority row layout and transactional port

### 14.1 Document identity

**Work package** Qualified authority row layout and transactional port · P8, prerequisite for P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/adapters/database/src/lib.rs` · **Design path** `docs/architecture/book-sync-at-scale.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `b580d226d0d5bc4027d13eba17136b2f475035cc` · **Review** Graph semantic APIs, PlatformRecords and provider/shared adapters inspected by relevant regions. Prior provider, revision and restore contracts reconciled.

**Authority and responsible component** Database adapter owns typed storage and the transaction boundary. Tenancy owns membership selection, and application and identity own authorization.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

### 14.2 Purpose and scope

Specify a concrete authority row layout and provider-facing operation shape for the sync work package. Preserve the previous five-field stamp's normative order. Local unclaimed prep.

### 14.3 Existing implementation

Generic Graph, SharedRecords and PlatformRecords support legacy mutation and reinstatement. They do not expose an isolated sync authority transaction. Prior staging schemas separate physical feed generations and active pointers. Storing new authority independently of arbitrary JSON removes ambiguity about which values were verified.

### 14.4 Architectural design

One deployment policy root is a proposed v2 profile choice. Each typed scope has a monotonic namespace revision. Book ownership references one scope, and the submitted device references one qualified Book. Receipt lookup remains bound to the active feed generation and current actor/device evidence. Policy evaluation and verified identity remain application authority.

### 14.5 Directory and file structure

Keep provider-neutral ports in existing database lib.rs and provider implementations in sqlite.rs and postgres.rs. Keep legacy record methods in their current files, with activated protected write constraints. Tenancy and identity stay outside the adapter. Design-only SQL below extends the existing sync architecture file, with executable migrations and test placement requiring later approval.

### 14.6 File-level specifications

Proposed object-safe writer boundary: `with_sync_write(&self, key: &BookKey, command: &VerifiedSyncCommand, decide: &dyn LockedPolicyDecision) -> Result<SyncCommit, SyncStoreError>`. The typed command holds qualified actor, device, batch and wire version, expected scope and revision evidence, and validated entry/claim material. LockedPolicyDecision evaluates a read-only supplied authority view, uses no provider callbacks or network I/O, and returns either authorized write/replay or a typed refusal. Review ownership of construction before activation. The writer opens a transaction, reads definitive facts, invokes the evaluator, verifies the revision set and commits durable results.

### 14.7 Behavioural contracts

Require a qualified policy root, then lock applicable owning organisation or standalone scope, Book, selected membership, device and subordinate rows in deterministic order. Scope ownership changes use the common order; discard older resolution if ownership changed before lock acquisition. Select only the owning organisation member for an attached Book. For SQLite require effective write transaction before definitive reads. PostgreSQL must demonstrate conflicts on the policy and revision rows protecting current authority. After live authorization check receipt/digest, then stage entries and actual confirmed outcomes. Replay returns the stored original response with no reapply. New writes combine authority, feed, cursor-independent receipt and audit requirements atomically. A policy evaluator may not hold a general Graph handle.

### 14.8 Data contracts

See the proposed table specimen below. Five inputs to the stamp are Book revision, selected namespace revision, selected membership revision, device revision and deployment policy revision, along with typed IDs and selected active feed generation. Use exact validated nonnegative signed-64 storage values. Reference active generation from the existing sync_v2_active row at read time. Active data and historical evidence remain stable across restore. Preserve per-device upload progress separately. Benchmarked handling of held metadata and durable publication remains a provider release gate.

### 14.9 Financial invariants

The transaction checks financial authorization prerequisites and protects immutable receipts, but journal posting stays with its own authoritative domain. Raw migration or authority writes do not invent financial history. Archive and cutover preserve data, sequence and outcomes.

### 14.10 Error handling

Reject unprovisioned authority, wrong scope, stale expectation, invalid data, blocked consistency, unknown commit and conflicting replay distinctly. All provider writes fail atomically on overflow or denial. An unresolved outcome triggers only a fresh authorized receipt inquiry on a qualified writer.

### 14.11 Integration

Connect via existing sync handlers and tenancy selector. Integrate verified deployment identity and application authority state before provider use. Register no live migration until each provider defines typed column/storage checks, transaction entrypoint and authoritative mutator coverage. Keep restore publisher and live writer capabilities separate.

### 14.12 Migration

Stage unique verified rows by deployment, ownership, member and issued device. Audit material facts before backfill and set initial revisions through controlled configuration. Preserve pre-cutover history. Validate foreign key and generation consistency under fences and qualify the deployed writer register before allowing protected writes. Staging errors never activate a partial view.

### 14.13 Security and privacy

Require a trusted semantic operation context before reaching the adapter. Preserve same-scope links and enforce strict role namespace and device owner associations at the application validator. No generic in-place overwrite of the active authority rows. Ensure protected fields stay guarded across all DAO and restore entrypoints.

### 14.14 Resource management

Use scoped indexes, checked arithmetic and explicit bounds on parsed command size and rows returned. The writer is bounded by deployment concurrency/timeout policy. The callback cannot perform external calls, wait on another backend or open a nested transaction during authorization.

### 14.15 Implementation sequence

1. Resolve trusted command construction and definitive action/session evaluation.
2. Finish provider-specific DDL, write permissions and transaction implementation.
3. Qualify old writer exclusion, staging/import and authoritative projection.
4. Run real-provider and end-to-end race, rollback and recovery gates.

### 14.16 Verification

Plan `qualified_book_cannot_cross_deployments`, `standalone_scope_requires_matching_book_id`, `device_owner_must_match_verified_subject`, `writer_reauthorizes_after_scope_fence` and `staged_rows_cannot_publish_without_complete_view`. Verify both SQL dialects and real runtime transactions. Document fixtures exercise schema constraints only.

### 14.17 Acceptance criteria

Proposal acceptance needs a concrete callable contract and closed producer/mutator ownership. Runtime acceptance requires exact scoped effect, no partial write, and idempotent receipt behavior in both real providers and restore paths. Neither test SQL nor an archive establishes runtime completion.

### 14.18 Outstanding decisions

D2 pending the verified context builder, action/session authority placement, provider transaction profiles, protected field mutation audit and deployment gate. This specimen is not registered as a migration.


### Authority row specimen for provider design review

Replace @integer@ with INTEGER on SQLite and BIGINT on PostgreSQL. Require SQLite foreign-key enforcement and typed bind/storage-class verification. Identifier shape, allowed member status and roles, and device owner matching are typed application invariants. This is additive candidate SQL for an isolated fixture, after the Batch 390 generation tables.

```sql
CREATE TABLE sync_authority_policy (
    deployment_id TEXT NOT NULL PRIMARY KEY,
    revision @integer@ NOT NULL CHECK (revision >= 0)
);
CREATE TABLE sync_authority_namespace (
    deployment_id TEXT NOT NULL,
    scope_kind TEXT NOT NULL CHECK (scope_kind IN ('standalone','organisation')),
    scope_id TEXT NOT NULL,
    revision @integer@ NOT NULL CHECK (revision >= 0),
    PRIMARY KEY (deployment_id, scope_kind, scope_id),
    FOREIGN KEY (deployment_id) REFERENCES sync_authority_policy (deployment_id)
);
CREATE TABLE sync_authority_book (
    deployment_id TEXT NOT NULL,
    book_id TEXT NOT NULL,
    scope_kind TEXT NOT NULL,
    scope_id TEXT NOT NULL,
    revision @integer@ NOT NULL CHECK (revision >= 0),
    CHECK (scope_kind <> 'standalone' OR scope_id = book_id),
    PRIMARY KEY (deployment_id, book_id),
    FOREIGN KEY (deployment_id, scope_kind, scope_id)
        REFERENCES sync_authority_namespace (deployment_id, scope_kind, scope_id),
    FOREIGN KEY (deployment_id, book_id)
        REFERENCES sync_v2_active (deployment_id, book_id)
);
CREATE TABLE sync_authority_membership (
    deployment_id TEXT NOT NULL,
    scope_kind TEXT NOT NULL,
    scope_id TEXT NOT NULL,
    subject_id TEXT NOT NULL,
    role TEXT NOT NULL,
    status TEXT NOT NULL CHECK (status IN ('invited','active','revoked')),
    revision @integer@ NOT NULL CHECK (revision >= 0),
    PRIMARY KEY (deployment_id, scope_kind, scope_id, subject_id),
    FOREIGN KEY (deployment_id, scope_kind, scope_id)
        REFERENCES sync_authority_namespace (deployment_id, scope_kind, scope_id)
);
CREATE TABLE sync_authority_device (
    deployment_id TEXT NOT NULL,
    book_id TEXT NOT NULL,
    device_id TEXT NOT NULL,
    subject_id TEXT NOT NULL,
    status TEXT NOT NULL CHECK (status IN ('active','revoked')),
    revision @integer@ NOT NULL CHECK (revision >= 0),
    PRIMARY KEY (deployment_id, book_id, device_id),
    FOREIGN KEY (deployment_id, book_id)
        REFERENCES sync_authority_book (deployment_id, book_id)
);
```

The policy row stores a revision beside authoritative publication, with the actual publisher and rule data verified separately. A membership may change namespace only through an authorized grant in that namespace. Every Book row joins only to its selected namespace for access. A standalone scope identifies its own Book. A retired Book or device preserves tombstones or equivalent non-reuse evidence. Define activation ordering with the active generation and per-profile write fence before registering a migration.


## Batch 395 — Session and policy ordering for protected transactions

### 14.1 Document identity

**Work package** Session and policy ordering for protected transactions · P8, prerequisite for P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/adapters/database/src/lib.rs` · **Design path** `docs/architecture/book-sync-at-scale.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `b580d226d0d5bc4027d13eba17136b2f475035cc` · **Review** Graph/provider proposal, API Live session writer paths and the prior authority/receipt architecture reconciled.

**Authority and responsible component** P8 owns storage interlocks. Identity owns session interpretation and application policy publication owns the active rule snapshot.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

### 14.2 Purpose and scope

Define one protected transaction ordering for session and policy changes. Preserve stable batch identity and v2 wire receipts from the earlier sync contract. This is unclaimed documentation-only preparation.

### 14.3 Existing implementation

The deployed-profile evidence remains open. In the pinned sources, session/refresh revocation uses process-local maps and policy role writes use separate generic mutations. Existing Graph has no v2 transaction with qualified session, current rule revision and receipt state. Batch 394 supplied a proposed Book authority layout without a durable session row.

### 14.4 Architectural design

The provider-owned qualified profile stores account eligibility and session authorization evidence in the same authoritative consistency domain as the protected write. All relevant revoke/activate, subject status and policy publication operations must participate in its fence. An external identity service is eligible only after an explicit consistency design is approved and qualified. Remote checks outside the transaction are advisory early checks.

### 14.5 Directory and file structure

Reuse the existing `rust/crates/adapters/database/src/{lib,sqlite,postgres}.rs` ports and providers, and the existing identity and tenancy owners. Existing provider tests own concurrency, restart and migration cases. The SQL specimen below illustrates the additional scope keys with no registered migration or source files.

### 14.6 File-level specifications

Proposed writer receives verified session credential, qualified Book/device, wire command and dependency expectation. Add the pure eligibility selector `check_sync_session(credential: VerifiedSyncBinding, row: Option<VerifiedSessionRow>, subject: VerifiedSubjectFence, now: TrustedUnixSeconds) -> Result<(), SessionGateError>`. Inputs are immutable typed copies/borrowable values, prevalidated to contain exact qualified identifiers, nonnegative i64 times and epochs; provider constructs them after decoding. The caller supplies a scoped durable subject fence even for an absent session. Selector has no cryptography, rule evaluation, I/O or wall-clock reads.

### 14.7 Behavioural contracts

For the isolated D4 selector apply each check in order and return the first failure:
1. If row is absent return UnknownSession.
2. Compare credential, row and subject deployment and subject IDs, and the credential and row session ID. If any differ return ScopeMismatch.
3. If subject eligibility is inactive return InactiveSubject. If row status is revoked return Revoked.
4. Compare credential epoch to row authorization epoch, and row subject epoch at issuance to the current subject epoch. Differences return StaleEpoch.
5. If now >= credential expiry or now >= row absolute expiry return Expired.
6. Otherwise return success. The input row's v2 profile admits only active or revoked; unknown is an invalid provider value and fails before this function. Idle expiry or further requirements, when required by a later approved profile, must be evaluated as an independent gate and cannot extend either expiry.

Transaction order for the proposed profile: deployment policy fence → qualified subject → session → applicable organisation or standalone authority → Book → membership → device → subordinate rows. Use one stable order within each rank. PostgreSQL takes locks compatible with reads only where every relevant publisher or revoker conflicts with them. SQLite acquires the protected writer before using definitive facts. Read current session and current policy while held, then evaluate Book and action and compare expected scope. Check time at definitive admission on a trusted provider-verified clock. If expected scope changes while acquiring locks, discard prior evidence and restart the lookup in a new transaction. Hold all relevant write fences through durable commit.

Order revocation and push by those common fences. If revoke commits first, the next qualifying read of authority refuses the write without any feed effect. If the push commits first, its original receipt remains valid history, with new access requiring an eligible session. If revoke rolls back, it does not revoke persisted authority. No promise about wall-clock response delivery order. Reauthorize before disclosing a stored receipt or cursor. A legacy v1 cache cannot answer the v2 status query.

### 14.8 Data contracts

Input evidence uses the existing generation and five-field Book authority stamp, plus a separate subject and session epoch. The two are checked independently. Session ID is deliberately excluded from immutable batch identity so eligible reauthentication can recover a retry. A subject-wide revocation or account suspension advances subject epoch atomically; exclusion holds even if the session row was not touched. Restore must prove externally acknowledged revocation and receipt continuity or refuse protected activation. Evidence rows archive revision and status without secrets. Case, role labels and display data do not encode state.

### 14.9 Financial invariants

Neither session verification nor role publication grants financial authorization by itself. Denial or failed commit leaves Book sequence, journal state and receipts unchanged. A successful sync write preserves exact entry outcomes and scoped replay. Revocation only changes eligibility.

### 14.10 Error handling

Provider malformed data, conflict, deadline, unknown commit and authority unavailable are distinct. Use a fresh authorized receipt inquiry against the verified writer to resolve an uncertain committed result. A denied or unqualified authority read yields no protected receipt or cursor. Do not present a local reference check as production conformance.

### 14.11 Integration

Compose identity and tenancy outside generic storage and provide a pure action callback over the definitive read view. Do not call a network or external lifecycle service under transaction locks. An external policy or identity publisher with no matching completion ordering cannot enable this profile. Hosted and local adapters share the contract.

### 14.12 Migration

Stage subject and session mappings under the approved token profile. Do not infer active durable sessions from compatibility tokens or process-local maps. Require reauthentication for that cohort. Preserve existing device/Book ownership and historical receipts. Reconcile source revocations before activation. Withdraw legacy mutators from the protected profile first.

### 14.13 Security and privacy

Apply least scope and verify active policy state from its authoritative publisher. Require scoped subject and session proofs even for empty writes or log delivery retries. Persist only required evidence. Keep credential bytes and secrets out of rule revisions, audit rows and public errors.

### 14.14 Resource management

Use indexed identities, checked epochs, bounded transaction deadlines and configured lock retries. Keep the pure selector constant space with only bounded ID comparisons. Separate pruning/archival from active-state checks.

### 14.15 Implementation sequence

Land the isolated selector → close authoritative session/policy publisher placement → qualify schema and fences → migrate route and clients → verify real-engine races, recovery and configuration.

### 14.16 Verification

Plan `revoke_first_refuses_push`, `push_first_preserves_immutable_receipt`, `revocation_rollback_never_changes_visible_authority`, `revoked_subject_epoch_never_revalidates_old_session`, and `external_policy_publisher_requires_shared_fence`. Check both engines on independent connections and trusted deterministic time. Isolated design fixtures below do not exercise Vimbai routes or provider code.

### 14.17 Acceptance criteria

The typed selector is D4 in isolation for its input and first-error behavior. Transaction, issuer profile and release are D2 until all writers use the qualified fence and both real providers, identity integration and cutover pass conformance. No executable change in this batch.

### 14.18 Outstanding decisions

Authenticated context ownership, session/profile migration, policy-state publication, definitive expiry policy and provider qualification remain open. The following DDL is an isolated specimen only.


### Session authority row specimen

Run only in an isolated design fixture after the Batch 394 authority specimen. Replace @integer@ with INTEGER or BIGINT. SQLite connection must enable foreign keys; typed adapter checks storage classes. Production field placement and migration identifiers remain to be approved.

```sql
CREATE TABLE sync_subject_fence (
    deployment_id TEXT NOT NULL,
    subject_id TEXT NOT NULL,
    status TEXT NOT NULL CHECK (status IN ('active','inactive')),
    epoch @integer@ NOT NULL CHECK (epoch >= 0),
    PRIMARY KEY (deployment_id, subject_id),
    FOREIGN KEY (deployment_id) REFERENCES sync_authority_policy (deployment_id)
);
CREATE TABLE sync_session_fence (
    deployment_id TEXT NOT NULL,
    subject_id TEXT NOT NULL,
    session_id TEXT NOT NULL,
    status TEXT NOT NULL CHECK (status IN ('active','revoked')),
    authorization_epoch @integer@ NOT NULL CHECK (authorization_epoch >= 0),
    subject_epoch_at_issue @integer@ NOT NULL CHECK (subject_epoch_at_issue >= 0),
    expires_at @integer@ NOT NULL CHECK (expires_at >= 0),
    PRIMARY KEY (deployment_id, subject_id, session_id),
    FOREIGN KEY (deployment_id, subject_id)
        REFERENCES sync_subject_fence (deployment_id, subject_id)
);
```

The session key binds the subject and deployment. The provider also proves issuance from the qualified issuer. Preserve tombstones or equivalent non-reuse evidence and protect epoch transitions. The tables do not implement refresh-family rotation, token verification, device eligibility or live role publication. Profile activation requires each.


### Session eligibility fixtures

Synthetic baseline: credential (dep, alice, session, epoch 5, expiry 30); session (dep, alice, session, active, authorization epoch 5, subject epoch 7, expiry 40); subject (dep, alice, active, epoch 7). Time is 29 unless the case says otherwise. Under this baseline the selector returns success.

| Fixture | Expected |
|---|---|
| valid current evidence | Eligible |
| session absent | UnknownSession |
| wrong deployment | ScopeMismatch |
| wrong session ID | ScopeMismatch |
| wrong subject | ScopeMismatch |
| inactive with revoked session | InactiveSubject |
| revoked takes precedence over expiry | Revoked |
| stale credential epoch | StaleEpoch |
| subject revoked all | StaleEpoch |
| token expiry equality | Expired |
| session expiry equality | Expired |
| one second before session expiry | Eligible |

The disposable SQLite reference fixture executed both lock orders and the revoke-rollback case with independent connections. This checks the specimen's serialized outcomes and receipt preservation under the model. It does not exercise product adapters, registered migrations, real policy publication, or PostgreSQL.


## Batch 396 — Protected sync credential forwarding and retry boundary

### 14.1 Document identity

**Work package** Protected sync credential forwarding and retry boundary · P6, P8 and P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `gateway/go/main.go` · **Design path** `docs/architecture/book-sync-at-scale.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `3406cedc9ab01ff607cbadcdc38e3e5542608e5a` · **Review** Go AuthMiddleware, ValidateToken, reverse proxy Director and retry branches, Rust gateway check and runtime mount evidence reviewed.

**Authority and responsible component** Gateway owns transport. The engine owns verified route/credential admission and the store owns scoped mutation durability.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

### 14.2 Purpose and scope

Specify how existing gateway mounts forward protected sync v2 to the canonical engine operation and prevent retries from being mistaken for new commands. Local, unclaimed preparation under AGENTS.md section 8.

### 14.3 Existing implementation

Go AuthMiddleware strips several caller headers and forwards compatibility identity fields after token verification. Its proxy sets a configured target and may strip mount prefix. The resilience path clones request and body. Rust gateway verifies legacy token and may run an internal membership probe before rewriting the mount. None of those observed paths proves protected v2 header, session or forwarding behavior.

### 14.4 Architectural design

Resolve the registered v2 push or pull operation after verified mount mapping, using exactly one protocol selector and one Book identity. For the hosted profile forward the original access credential only to the verified configured engine over its qualified protected connection. The engine verifies it once under the new profile, then orders admission against live session/member/device facts. No intermediary claim header becomes the engine's source of authority. Use the same authenticated scope on direct and local serving.

### 14.5 Directory and file structure

Go transport work stays in `gateway/go/main.go` and `gateway/go/middleware/auth.go`, with existing config and route tests. Rust path work stays in `rust/crates/adapters/gateway/src/gateway.rs` and the normal runtime app composition. API `records.rs` and `tenancy_gate.rs` own typed command extraction and protected outcomes. Use existing file structures and test harnesses.

### 14.6 File-level specifications

Classify the registered rewritten route/method plus protocol marker into a typed protected operation. Derive path Book from the engine registration and require any supplied Book selector to agree. Accept one nonempty Authorization header under the configured protected profile. Preserve original credential and v2 marker through a successful checked rewrite. Do not construct a new bearer assertion in the gateway. Pass typed scope only after engine verification.

### 14.7 Behavioural contracts

Reject ambiguous authorization/protocol header values and failed or unsupported rewrites before protected dispatch. Reserve compatibility identity, role, Book tier and seek headers from caller authority. Clear internal aliases at ingress and keep only independently validated Book selectors. Route-specific native paging and replay own v2. Unqualified transport returns unavailable and does not fall back to a weaker mode. Direct engine invocation uses the same credential verification and scope rules.

Disable transparent gateway retries for v2 mutations in the initial profile. A lost signal returns a bounded unknown/unavailable response where possible. The client can retry the same stable batch using live authority and canonical receipt resolution. Do not emit an extra gateway-generated mutation event on replay; durable audit and effects belong to the writer. Read retries still require a separately verified transport policy and must keep the same cursor/scope. No route may inherit v2 behavior solely by prefix.

### 14.8 Data contracts

Transport keeps original authenticated bearer bytes, route selector, Book path, stable batch fields or opaque cursor. The qualified engine binds actor, Book and device and refuses divergence. Canonical path, selector and audience never come from an unauthenticated forwarded assertion. Keep configured upstream name separate from a caller-supplied host. Local runtime can pass the original credential in-process to the same engine verification.

### 14.9 Financial invariants

Gateway transport does not decide financial posting or make a new committed entry. Unknown-result recovery must not synthesize a receipt or duplicate a ledger effect.

### 14.10 Error handling

Map invalid duplicate selectors to bad request, unsupported version to the negotiated response, invalid identity to masked authentication failure, and failed verified upstream to unavailable/unknown outcome. Scope or protected headers are not included in public errors. Detect invalid rewrites prior to execution.

### 14.11 Integration

Qualify mounted Go and Rust paths, direct API, local runtime and sync server. Check actual wire passthrough, protected endpoint ownership and route compilation on startup. Document supported transport and local execution profiles. Ensure the engine does not trust ambient application forwarding settings for v2.

### 14.12 Migration

Stage transport qualification for the old and new clients. Expose v2 only on approved routes when both client and provider implement the verified profile. Older tokens and misses do not downgrade v2. Keep previous client routes within their explicitly reviewed compatibility policy.

### 14.13 Security and privacy

Protect original credentials on every hop, including redirect behavior, configured target, logging, CORS for supported clients and any intermediary network adapter. Route config and credential metadata are controlled deployment inputs; untrusted caller headers cannot establish trusted verification. Keep runtime checks independent of client display logic.

### 14.14 Resource management

Use configured credential/body/query lengths, bounded connection and parsing budgets and per-route timeout. Preserve cancellation and release resources at refusal. Remove potentially unbounded legacy buffering from the new protected branch.

### 14.15 Implementation sequence

1. Approve the route, credential and protected connectivity profile.
2. Implement exact runtime dispatch and retry opt-out through existing owners.
3. Wire current session/member checks and provider conformance.
4. Test runtime parity and fail-closed configuration before activation.

### 14.16 Verification

Plan v2_bearer_survives_qualified_mount, duplicate_credential_refused, legacy_assertion_cannot_construct_v2_context, protected_upstream_unavailable_never_downgrades, and v2_mutation_proxy_attempted_once. Confirm same-batch recovery in the actual engine, and check Go, Rust direct and local paths independently.

### 14.17 Acceptance criteria

Integrated D4 requires signed-token and qualified profile coverage, matched route registry, direct/runtime consistency, replay and no-downgrade evidence. Operational acceptance additionally requires deployed configuration and protected transport verification. Archive and fixtures do not establish those outcomes.

### 14.18 Outstanding decisions

Qualified connection identity, proxy configuration, approved algorithm and key profile, and live provider behavior remain D2. No runtime changes or preflight.


## Batch 397 — Protected session-backed credential issuance

### 14.1 Document identity

**Work package** Protected session-backed credential issuance · P2 and P8 prerequisite for P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/apps/api-server/src/identity.rs` · **Design path** `docs/architecture/book-sync-at-scale.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `94be4da84f70d7771c4a8214abe42b76c562a930` · **Review** Identity HTTP sign-in, MFA, legacy session/refresh issuance, password change and session revoke paths inspected.

**Authority and responsible component** API identity orchestrates completed authentication. Identity owns credential signatures and the durable provider owns session and key fences.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

### 14.2 Purpose and scope

Specify the first-party protected issuance boundary and the transaction handoff that prevents rolled-back, revoked or stale evidence from admitting protected sync. Preserve the Batch 395 session fences and Batch 396 verified claims.

### 14.3 Existing implementation

The password and MFA completion paths call sign_in_answer. It issues a legacy access token before allocating a process-local session ID and separately writes process-local refresh state. The refresh path looks up, removes and replaces tokens in separate lock acquisitions. Legacy revoke deletes from one map at a time. Existing legacy challenge handling can record the raw MFA code in audit details. These paths do not establish a qualified durable protected session or release rule.

### 14.4 Architectural design

Use explicit protected profile negotiation fixed by configured runtime routes. The identity service takes internal evidence of completed configured authentication, including MFA where required, and creates a scoped durable session using provider authority. The proposed initial protected profile requires renewed authenticated entry on expiry, with protected refresh deferred. An old access token, legacy refresh grant or MFA challenge is insufficient proof of a completed protected authentication. Offline-local qualification uses an independently managed local issuer and provider under the same contract.

### 14.5 Directory and file structure

Use existing api-server identity.rs for composition, identity accounts.rs for principal authentication results, identity jose.rs and claims.rs for signing-contract data and verification, and the existing transactional storage capability through the sync provider design. Use existing tests/identity_http.rs for HTTP migration and integration tests. The sync runtime consumes verified evidence through registered operation admission. Schema DDL for key authority qualification and signing-provider configuration depends on the backend conformance package.

### 14.6 File-level specifications

Propose internal `prepare_protected_session(completed: CompletedAuthentication, profile: &CompiledSyncCredentialProfile) -> Result<CommittedProtectedSession, IssueError>` and `issue_protected_access(session: &CommittedProtectedSession, profile: &CompiledSyncCredentialProfile, signer: &dyn ProtectedSigner, now: TrustedUnixSeconds) -> Result<ProtectedAccess, IssueError>`. CompletedAuthentication originates in the selected credential and factor flow. Its subject, deployment, subject epoch and freshness come from checked authority. The committed handle is private, deployment-scoped and includes durable session ID, epoch and exclusive session expiry. The signer accepts a typed profile-specific signing input and holds no application role. Use the mapper's exact header and claim shape.

### 14.7 Behavioural contracts

1. Resolve the approved deployment profile and require completed, fresh authentication. Reject or require renewed verification for inactive subject, stale factors or revoked authentication evidence. Eliminate raw challenge messages from protected audit paths before qualification. Consume required one-use authentication challenge evidence atomically with session creation under the subject fence or via an approved equivalent.
2. Commit the new session row and redacted issuance evidence with a durable operation outcome. Use a securely generated opaque session ID with transactional uniqueness. After an uncertain commit, resolve against that same operation outcome. If unavailable withhold the credential. Never blind-create a session on an unknown result.
3. From the committed scoped session, recompute current eligibility and take a signing reservation for the active key and trusted time. Compute exp = min(session expiry, iat + configured access lifetime) using checked nonnegative signed 64-bit seconds. Require exp > iat and the lifetime within profile limits. Sign header and claims with the reserved key.
4. Before releasing a response, recheck active subject and the same session epoch, time and signing reservation using a definitive read. Reject if this read observes a revocation, signing closure or key unavailability. The subsequent engine command always rechecks current authority. Concurrent revocation after the release check can still prevent use. A failure after session commit leaves auditable session state, with no signed token or factor material in receipts or logs. A retry of the same internal operation may re-sign only under current authority and continued approved freshness; otherwise require renewed authentication.
5. The engine holds or definitively orders against the live key revocation fence while admitting/mutating or disclosing a scoped receipt. Within Batch 395 ordering, acquire key fence after deployment policy and before subject and session. Identity mutations touching multiple fences use that order. Reject revoked keys even when older public-key snapshots validate the signature. In-flight credentials can use normally retired keys only inside their qualified verification overlap. Publication or clock failure renders the protected profile unavailable. Document any distributed equivalent and prove a definite ordering before activation.

### 14.8 Data contracts

Protected result contains access token, bearer type and actual remaining lifetime only. Use the Batch 395 durable session schema and Batch 396 claims. The minimal new key-fence state records scoped profile revision, key ID, verified policy revision, current permission to verify, exclusive verification cutoff and revocation state. Nest key identity under deployment and profile, and bind proof to exact kid and immutable public-key identity. The signer's reservation is private evidence of key issuance status and time. Operation receipts carry outcome metadata without credential bytes.

### 14.9 Financial invariants

Credential issue, retry, rotation and sign-out cannot mutate a financial sequence or receipt. Protected session attests identity. Active organisation membership still governs attached Books under ADR-010, and domain authorities retain posting.

### 14.10 Error handling

Return protected authentication refusal for incomplete or stale evidence and unavailable for a qualified issuer/clock or transaction failure. Ambiguous commit cannot return a credential until resolved. An evicted or obsolete pending authentication requires a new approved sign-in. Keep user, key and credential diagnostics masked at public boundaries.

### 14.11 Integration

Identity runtime owns trusted clock injection and authentication completion. Provider owns session/revoke-all commit, key-fence verification and recovery. Route policy owns negotiation, with strict compatibility checks against the existing UI and native clients. During shutdown, stop issuing before releasing the signer and allow pending commits to resolve without new output. Store no credential text in receipt state.

### 14.12 Migration

Activate only for explicitly qualified environments. Do not backfill durable protected sessions from process-local legacy maps or imported SSO tokens. Reauthenticate once when moving a client to the protected profile. Do not change existing login/refresh response behavior while legacy routes are supported. A disabled protected rollout with live sessions leaves those sessions subject to expiry and authorized revocation. Backup and recovery must preserve fences with the required trust domain and monotonic revisions.

### 14.13 Security and privacy

Treat issuance as a high-value mutation. Do not echo submitted factors or credential bytes. Audit challenge issue and verification with outcome metadata only. Before qualification, trace every factor-delivery and audit path that can issue protected authentication. Mask account-enumerating failures and align rate limits with existing runtime governance. Signing keys stay under deployment-specific custody.

### 14.14 Resource management

Limit pending auth work, signer concurrency and provider queueing through configured budgets. Use fallible entropy and bounded retry after a proven random-ID collision, with no partial credential release. Cancel expired signing work and release opaque reservations. Retain redacted session and authority evidence per the established retention policy.

### 14.15 Implementation sequence

1. Resolve verifier contract, issuer capability, clock and live key/session store ordering.
2. Complete authentication and protected audit qualification. Implement transactional issuance and durable reconciliation.
3. Qualify UI/runtime negotiation, sign-in failure behavior and live gate parity.

### 14.16 Verification

Plan protected_login_no_token_before_commit, protected_mfa_missing_factor_refused, protected_audit_omits_factor_values, protected_entropy_failure_atomic, protected_issuance_lost_commit_resolved_once, protected_signout_during_signing and protected_key_revocation_orders_with_sync_write. Test signing and provider faults independently and in hosted/local conformance.

### 14.17 Acceptance criteria

Implementation readiness requires approved route negotiation and completed-auth evidence, live session/key fence and commit receipts, key migration and compatible tests. Implementation acceptance requires passing the named product tests. Operational acceptance requires real provider race, restart, compromise and recovery evidence per deployment profile.

### 14.18 Outstanding decisions

Durable protected challenge and session transaction integration, qualified signer and key fence publication, response/route negotiation and provider evidence are D2. Authenticated external SSO exchange and protected refresh need separate design work.


## Batch 398 — Live key fence and provider order

Use the shared [live key contract](../design/components/rust/crates/adapters/database/src/lib.rs.md) and the [SQLite](../design/components/rust/crates/adapters/database/src/sqlite.rs.md) and [PostgreSQL](../design/components/rust/crates/adapters/database/src/postgres.rs.md) execution rules. The key fence is acquired between the deployment policy and subject fences. Push, receipt recovery and bounded pull apply the same key checks.

### Live key fence schema specimen

Use INTEGER and BLOB for SQLite, and BIGINT and BYTEA for PostgreSQL. IDs require exact comparison and valid configuration bounds. Apply the typed decoder, monotonic publication and deployment constraints from the shared contract. This additive specimen is for design verification only.

```sql
CREATE TABLE sync_protected_key_fence (
    deployment_id TEXT NOT NULL,
    profile_id TEXT NOT NULL,
    key_id TEXT NOT NULL,
    key_identity @bytes@ NOT NULL CHECK (length(key_identity) = 32),
    revision @integer@ NOT NULL CHECK (revision >= 0),
    issue_from @integer@ NOT NULL CHECK (issue_from >= 0),
    issue_until @integer@ CHECK (issue_until > issue_from),
    verify_until @integer@ CHECK (verify_until IS NULL OR
        (issue_until IS NOT NULL AND verify_until >= issue_until)),
    revoked @integer@ NOT NULL CHECK (revoked IN (0, 1)),
    PRIMARY KEY (deployment_id, profile_id, key_id),
    FOREIGN KEY (deployment_id) REFERENCES sync_authority_policy (deployment_id)
);
```

### Live key gate reference evidence

The synthetic scope is `dep/sync`. The old key accepts signed issue times in [10,20) with exclusive verification cutoff 40. Default verification time is 30. A new key enters at 20 with no cutoff. Test key identity digests are synthetic.

| Selector case | Result |
|---|---|
| Normal rotation overlap | Eligible |
| No matching row | UnknownKey |
| Incorrect deployment | BindingMismatch |
| Incorrect profile | BindingMismatch |
| Incorrect key ID | BindingMismatch |
| Different public key identity | BindingMismatch |
| Revocation overrides retirement | Revoked |
| Retirement equality | Retired |
| One second before retirement | Eligible |
| Issued before opening | IssueOutsideWindow |
| Issuance closure equality | IssueOutsideWindow |
| Issue and verify intervals still open | Eligible |

Reference transactions ran with Python SQLite 3.53.1 on disposable WAL databases and independent connections. Revoke-first left high water unchanged. Push-first retained the original receipt, denied the revoked credential, and disclosed the original bytes under a different eligible key. Revoke rollback permitted a subsequent push. A held receipt read excluded the revoker and the next read denied the revoked key. A prior deferred WAL snapshot still saw the old state, while a fresh immediate transaction saw revocation, including after reopening the database.

The fixture exercises key scope, receipt selection and sequence in the specimen. Signed claims, full session/membership admission, registered migrations, SQLite adapter execution, and PostgreSQL row locks were outside the executed test.


## Batch 399 — Provider qualification, publication and recovery

See [provider selection](../design/components/rust/crates/adapters/database/src/choose.rs.md), [publication and restore](../design/components/rust/crates/adapters/database/src/dump.rs.md) and [runtime activation](../design/components/rust/apps/api-server/src/lib.rs.md). A backend flag, a saved backup and a listener each represent different facts. Protected activation requires a qualified writer, known authority lineage and reviewed route composition.

### Provider qualification reference evidence

Default case declares deployment `dep`, profile `sync`, exact agreed schema, writer generation 3 and the expected provider. Typed evidence flags model already-verified writer, durability, protected contract and recovery. Only these decisions were executed against synthetic data.

| Scenario | Decision |
|---|---|
| Explicitly disabled and missing selection | Disabled |
| Enabled with no selection | MissingSelection |
| Hosted with SQLite selection | UnsupportedProvider |
| Device with JSON or alternate backend | UnsupportedProvider |
| Hosted with no evidence | EvidenceUnavailable |
| Device with PostgreSQL evidence | ScopeMismatch |
| Wrong deployment and schema | ScopeMismatch |
| Wrong profile | ScopeMismatch |
| Schema mismatch and non-writer | SchemaMismatch |
| Read replica evidence | WriterUnqualified |
| Device durability unqualified | WriterUnqualified |
| Generic transaction capability only | ContractUnqualified |
| Stale generation | RecoveryUnqualified |
| Greater unselected generation | RecoveryUnqualified |
| Matching scalar generation without frontier proof | RecoveryUnqualified |
| Qualified hosted | Eligible |
| Qualified device | Eligible |

Using Python SQLite 3.53.1, the backup specimen captured one WAL database on either side of a transaction that persisted revocation and an illustrative receipt. On reopen the older image contained neither change. The later image contained both changes with exact receipt bytes. The joint transaction in this fixture is a snapshot visibility witness only. It does not redefine the separate key publication and sync transactions. It does not prove recovery authorization, independent frontier durability, Vimbai adapter behavior or PostgreSQL failover.


## Batch 400 — Key publication and replay checkpoint

The [identity representation](../design/components/rust/crates/platform/identity/src/lib.rs.md), [provider transaction](../design/components/rust/crates/adapters/database/src/lib.rs.md) and [cutover checkpoint](../design/components/rust/apps/store-move/src/lib.rs.md) specify separate owners for canonical intent, immutable commit outcome and verified recovery. Publication has its own scoped operation identity. A retry may recover an exact committed outcome under current authorization. Recovery requires the authority chain at its trusted checkpoint and complete Book replay evidence.

### Publication reference evidence

The default command scope is deployment `dep`, profile `sync`, operation `op1`, kid `k1` at expected revision 7. The activation fixture uses time 10, the close fixture uses cutoffs 20 and 40, and the stage fixture uses the canonical P-256 generator point and a maximum lifetime of 30 seconds. These fixtures test byte layout using already validated values. No deployment approval or key material is exercised.

| Canonical encoding fixture | SHA-256 |
|---|---|
| Revoke opcode 04 | `9c7026d5ba668316e265f6ad75d45459077b2a31576cd04e5d2ba011bdc745f1` |
| Activate opcode 02 | `d5ccc100c9cff40885c7df0f39b483a0f3f28dd29e1e66bc2f8e71084d6da9a3` |
| Close opcode 03 | `36d8a946eb422c7a07452f4ee6cf7b0cd82746feb4b2cd8e408702c3f8d180a7` |
| Stage opcode 01 | `fcb6332d02f7634fbfc6a71782e34ea5962830292888c26deb7df4b8a5e0cc5c` |
| Exact UTF-8 byte length | `4e35713b1c8a85a84d9c72d3df7fc6a56f1dc0e9c29b401dfbc8b70232320f18` |
| No Unicode normalization | `8789d6eb491083f28c4b34ba11798f284d15f96b1aac17af4ceb3138b4224967` |
| Maximum supported revision | `021451debbfe43c045e989cac3ee826a08059fb38c1d53ab6b2c54fe6e657461` |

Revoke command canonical hex is `76696d6261692e73796e632e6b65792d7075626c69636174696f6e2e763100000000036465700000000473796e63000000036f7031000000026b31000000000000000704`. The example committed receipt hex is `76696d6261692e73796e632e6b65792d7075626c69636174696f6e2e726563656970742e7631009c7026d5ba668316e265f6ad75d45459077b2a31576cd04e5d2ba011bdc745f1000000000000000000000000000000000000000000000000000000000000000000000000000000080401000000000000000a010000000000000014010000000000000028`. Seven encoding vectors matched independently assembled bytes and OpenSSL SHA-256 hashes. Seven invalid action/range/length vectors were rejected in the reference encoder. These checks did not exercise a product decoder or EC point validator.

A disposable SQLite receipt specimen verified rollback, commit, exact replay after revision advances, conflicting reuse, authorization before lookup, and separate profile scope. It uses a simplified catalog and provider logic, without a real publisher credential, live key admission, provider failover or acknowledgment.


## Batch 401 — Per-Book proof and protected replay

The [receipt proof codec](../design/components/rust/crates/adapters/database/src/dump.rs.md) binds original batch receipt bytes to a declared Book view. [Cutover](../design/components/rust/apps/store-move/src/lib.rs.md) compares that evidence to the independent trusted checkpoint as one step toward promotion. [Offline sync](../design/components/rust/crates/platform/offline-sync/src/sync.rs.md) requires the qualified writer and current authorization before replay or definitive absence.

### Book receipt proof reference evidence

Default deployment is `dep`, Book `book`, source generation `g` and high water 3. The one-row golden has actor `a`, device `d`, batch `1`, a request digest of 32 zero bytes, committed high water 3 and receipt `{"ok":true}`.

| Golden | SHA-256 |
|---|---|
| Empty | `271d57e316429b13052ec498a6c527d8d3ca70c26dab1f1b21ffb33de4c552e0` |
| One receipt | `3fc992ba16ba01fe804bfafa50a3710f4a481b15f555e52df070c174d23ad3e9` |

The one-row canonical stream hex is `76696d6261692e73796e632e626f6f6b2d72656365697074732e7631000000000364657000000004626f6f6b0000000167000000000000000301000000016100000001640000000131000000000000000000000000000000000000000000000000000000000000000000000000000000030000000b7b226f6b223a747275657d000000000000000001`. Both goldens matched an independently assembled byte layout and OpenSSL. Eight proof-binding cases detected omissions or changes to receipt, request, scope or watermarks. Five negative cases rejected duplicate or descending keys, row high water beyond view, an empty receipt and a source read error.

A disposable SQLite 3.53.1 specimen read the existing v2 schema's batch projection in page sizes 1, 2 and 4. It isolated physical Book and generation, reproduced equal proof from a staged generation projected with the source label, and showed a missing physical generation's empty query. The latter illustrates why an empty result still requires separate writer and scope proof. It does not exercise authorized live provider, real staging mapping, checkpoint signature or PostgreSQL.
