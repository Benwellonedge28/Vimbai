# dump.rs design contract

## As built, 2027-01-01

The store counts each kind before it is read (`PlatformRecords::count`), and the whole kind is then read in one listing in the order it was written. A
listing that returns another number than was counted means the store changed while it was read, and the dump is refused. A dump is no longer held to
the newest few of a kind: `Dump::everything` takes every record, and `Dump::take` refuses only when a kind holds more than the limit the caller set.
People are carried under `Person`. A dump taken from a store that still holds them under `Account` (a Neo4j store, or an older SQLite or Postgres one),
and a dump file written before, carry each person under `Person`, told apart from a ledger account by having no Book.

| Rule | Where tested |
| --- | --- |
| A kind of more than the limit is refused with the count it holds | `a_dump_that_would_leave_records_out_is_refused` |
| A moved Book keeps the order its records were written in, so a leave balance carries on from the last month | `a_used_book_moves_whole_and_carries_on` (`apps/store-move/tests/working_book.rs`) |
| A dump has a manifest: the count and SHA-256 digest of each kind and of the edges, the same whatever order the records were read in | `a_manifest_names_a_changed_figure_a_missing_record_and_nothing_when_they_agree` |
| Two manifests are compared kind by kind, and a changed record or a missing one is named | `a_manifest_names_a_changed_figure_a_missing_record_and_nothing_when_they_agree` |
| A restore cut off part way and run again arrives once and whole; an edge written twice is one edge in every store | `every_kind_of_another_crate_arrives`, `every_kind_of_another_crate_arrives_in_postgres` |

A record's digest line is its id, a tab, and the record written with its keys sorted, so the same record always gives the same bytes. `restore`
is now `restore_records` for a range of the restore order and then `restore_edges`, so a move can write a batch at a time.

## As built, 2026-12-26

A dump is everything the store holds, or a refusal that says why.

| Rule | Where tested |
| --- | --- |
| The store is asked which kinds it holds (`Graph::kinds_held`). A kind this build does not know stops the dump and is named | `tests/every_kind_is_carried.rs`: `a_kind_this_build_does_not_know_stops_the_move` |
| Every kind declared anywhere in the workspace is on `KINDS` or `KINDS_OF_OTHER_CRATES`. A new kind that is not fails the build's tests | `every_kind_in_the_workspace_is_on_the_list` |
| More records of one kind than the limit is a refusal, not a shorter dump | `a_dump_that_would_leave_records_out_is_refused` |
| Each kind of another crate arrives unchanged, in SQLite and in PostgreSQL | `every_kind_of_another_crate_arrives`, `…_in_postgres` |
| Records are written oldest first, so a store that breaks a tie by the order of writing lists them as before | `records_are_listed_in_the_same_order_after_a_move` |

The second list repeats two words for each kind of another crate, because this crate cannot depend on the crates above it. A record is stored by its
label alone. `Account` is the label of both a ledger account and a person's account, so one entry carries both.

A store that cannot say what it holds refuses the dump. The reading of the older Neo4j store is written but has not been run against a real one.

**Not covered.** The dump is not taken at one instant: stop the writers before a move. A restore that stops half way leaves what it had written.

**Contract:** TRUST6-007 · **Owner lane:** Database adapter · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/dump.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Export exactly authorized scope/cut and manifest with integrity evidence; export does not authorize restore.

## Boundary and compatibility

The adapter enforces approved scoped persistence and conditional barriers. It cannot mint authority, decide accounting policy, or author a financial effect independently. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

DumpCoverageIncomplete cannot be certified complete. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-007-A1

Interrupted dump cannot present shared artifact as complete; foreign scope never serialized. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 105 readiness rider: Version intentional restore transformations and fail on missing lineage

[Review scope](../../../../../review/BATCH-105-MIGRATION-ACTIVATION-PACKET.md). Existing design and scoped repository observations reconciled in this migration and activation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `460719f631875ef8d0f735d6a12f91d8787c3a35`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Store owns raw record/edge custody; identity owners decide safe reactivation.

**Typed input and preconditions:** ManifestFormat, cut, ordered per-kind records, typed stable endpoints, before/after transformation decisions, digest and independent readback..

**Required result:** Preserve opaque records and recorded relationships, not graph reconstruction. Explicitly log the pinned inactive-session and restored protected-workflow transformations by record/rule while retaining origin references.

**Failure/no-effect boundary:** Line-valid JSONL is not completeness. Require count, root digest and explicit end marker; incomplete edge endpoints, unknown duplicate identities or transform drift block activation.

**Acceptance cases (NotRun):**

- B105-05-A: Truncate export on a valid line boundary: parser may read complete lines but qualification rejects missing close manifest.
- B105-05-B: Session preserved historically as inactive while protected workflow retains original ID and restored evidence marker; neither reactivates automatically.


## Batch 110 readiness rider: Version full scope versus ledger-only archive

[Review scope](../../../../../review/BATCH-110-BACKUP-RECOVERY-PACKET.md). Existing design and scoped repository observations reconciled in this backup and recovery packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `460719f631875ef8d0f735d6a12f91d8787c3a35`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Store dump owns raw entries and edges; policy governs restored state

**Typed input and preconditions:** ScopeSet, family list, archive kind, cut, approved transformations and exact authenticated file bytes; pinned bundle serializes records and edges separately and transforms restored authority records..

**Required result:** Require immutable manifest and typed coverage; compare original IDs plus every declared transform and endpoint after load.

**Failure/no-effect boundary:** Never reconstruct relationships from numeric equality or elevate archived grants into current authority.

**Acceptance cases (NotRun):**

- B110-06-A: A ledger-only artifact verifies its three families but cannot assert identity or device recovery.
- B110-06-B: Same totals with missing journal/account edge blocks qualified parity.


## Export frontier and edge closure evidence

### Ownership

This file owns complete authorized archive cut and independently reopened bytes.

### Does not own

This file does not own restoring grants, activating target writers, or claiming posting from export.

### Invariants

Legacy Dump::take reads each kind under label limits and exports edges. Qualified archive checks exhaustion per kind at one snapshot and all edge endpoints under approved scope, preserving missing endpoints as incomplete evidence rather than dropping edges. Manifest requires byte-verification and independent restore qualification; export itself is not activation.

### Integration

~~~text
Authorized store snapshot, full scoped rows and relationships
   ↓
Export frontier and edge closure evidence
   ↓
Restore verifier and migration reviewer
~~~

### Scalability

Page records/edges on pinned cut; a full page is not terminal unless an independently observed exhaustion marker confirms it.

### Determinism

Use stable scoped identity and direction for every edge, ordered source positions and explicit type manifests.

### Resource safety

Keep intended privacy filters explicit and never preserve active grant status through a restore.

### Errors

ArchiveCoverageIncomplete, MissingEdgeEndpoint, ReopenMismatch.

### Serialization

Cut/schema IDs, exact file checksums, by-kind exhaustion and directed edge inventories.

### Testing

**Proposed; NotRun.** Required row lies just past per-kind limit and an edge references it. Archive cannot certify Complete until continuation reads it and reopened archive matches the inventory.

---

## Reconciled contract: src/dump.rs — implementation contract

> Merged unchanged from the former design overlay. The source has changed since it was written, so check its statements about existing behaviour against the code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## src/dump.rs — implementation contract

Source: `rust/crates/adapters/database/src/dump.rs`. Commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`, blob `5a7222bf4682b1922a239e6ee0b9a31eb70e8384`. Complete source inspection; proposed D2 candidate, unclaimed local draft. D4 requires consumer and backend reconciliation.

### Authority and boundaries
Own portable persistence representation, not accounting semantics, identity issuance or backup scheduling. Existing KINDS list, Dump/Entry/Edge/Restored and take/to_text/from_text/restore/differences are legacy compatibility interfaces. Export currently lists each kind with a limit, then reads all edges separately; clean line-boundary truncation is undetectable, restore can partially write, comparison collapses duplicate keys. Do not certify legacy dumps as complete.

### Proposed contract
`ExportScope` binds deployment, selected Books and permitted record classes; `ExportManifest` binds format/schema versions, snapshot identity, registry digest, scope, ordered chunk digests, record/edge counts and completion marker. `export(snapshot: &dyn ExportSnapshot, scope: &AuthorizedExport, sink: &mut dyn ExportSink, budget: &ExportBudget) -> Result<ExportManifest, ExportError>`; `stage_restore(source: &mut dyn ExportSource, authorization: &RestoreAuthority, budget: &RestoreBudget) -> Result<ValidatedStage, RestoreError>`; `activate(stage: ValidatedStage, fence: RestoreFence) -> Result<RestoreReceipt, RestoreError>`. These are proposed types; Graph authority owns snapshot and transaction implementation. No public constructor for authorization or validated stage.

### Algorithm and invariants
Acquire consistent backend snapshot or refuse complete export; enumerate registered and discovered kinds, refuse unknown unsupported types rather than omit. Traverse stable composite identities using snapshot-bound cursors, check uniqueness and scope on each row, preserve exact decimals and typed values. Edges include scoped endpoint identities, type and multiplicity; validate referential integrity and permitted cross-scope relationships. Stream bounded chunks with canonical encoding and digest; finalize signed manifest only after all pages and counts verified. No fixed total row cap; budget exhaustion produces incomplete resumable checkpoint, never complete manifest. Restore verifies signature against locally trusted authority, digests, schema, counts, duplicates and endpoints before activation. Stage in isolated storage; reconcile financial balances and audit chains using domain validators; fence writers, atomically switch generation or refuse backend lacking safe activation. Resume by stage/chunk digest, never replay active writes blindly. Restore revocation and replay watermarks through identity authority; invalidate old sessions if freshness cannot be proved. Preserve original source until independent verification. Legacy JSONL import explicitly unverified until independently reconciled; no silent merge or ID rewriting.

### Security, resilience and integration
Export is privileged, encrypted to authorized recipient, with protected keys and scoped audit; no secret material in diagnostics. Backup retention and residency deployment-controlled. Backpressure, cancellation, disk exhaustion and interrupted streams preserve previous active generation. Offline export requires no remote service. Integrate registry in lib.rs, snapshot adapters, common Money, identity recovery, migrations and store-move consumers; no claim these interfaces exist yet. Safe Rust, checked counts and lengths, bounded parser depth, no whole-export memory requirement.

### Acceptance criteria
1. More records than a page budget export completely via continuation.
2. Concurrent writes cannot produce mixed-snapshot edges and records.
3. Truncation at a valid line boundary fails manifest verification.
4. Duplicate scoped record keys fail before activation.
5. Missing or cross-scope edge endpoints fail validation.
6. Unknown record kind cannot silently disappear.
7. Failure midway through restore leaves active generation unchanged.
8. Retry of a verified chunk does not duplicate data.
9. Exact decimal values and edge multiplicity survive backend round trip.
10. Restored revocation state cannot silently reactivate expired or revoked sessions.


### Batch 391 — Verified export of sync replay evidence

#### 14.1 Document identity

**Work package** Verified export of sync replay evidence · P6, P8 and P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/adapters/database/src/dump.rs` · **Design path** `rust/crates/adapters/database/src/dump.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `5a7222bf4682b1922a239e6ee0b9a31eb70e8384` · **Review** Export, parser, restore, comparison and swap call sites inspected.

**Authority and responsible component** Database export owns the evidence format. Providers own consistent snapshot enumeration.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

#### 14.2 Purpose and scope

Qualify a versioned export manifest for Book generation continuity, including typed sync rows.

#### 14.3 Existing implementation

Dump::take iterates a limit per record kind and takes edges separately. from_text validates one line at a time without a completeness marker. restore reinstates rows one at a time. differences maps records by kind and id and can collapse duplicates. The generic format carries neither the proposed typed v2 tables nor their lease policy.

#### 14.4 Architectural design

Export from one verified read generation as streamed, bounded partitions with independent counts and digests. Store complete scope and schema evidence. Include outcomes and batch receipts; omit ephemeral leases.

#### 14.5 Directory and file structure

Extend the export contract, keep legacy Dump behavior explicitly compatibility-scoped, and route provider-specific enumeration through scoped snapshot ports.

#### 14.6 File-level specifications

Propose a versioned manifest with deployment, provider/build, generation, actual scoped counts, per-section SHA-256 digests, continuity watermark and completion proof. Stage into an empty isolated generation before publication.

#### 14.7 Behavioural contracts

Prove export completeness independent of page limit. Import verifies digest, unique qualified IDs and exact receipt/outcome cross-links before any live pointer changes. Repeat stage uses same evidence and cannot mix generations.

#### 14.8 Data contracts

Include durable entry, outcome, batch, authority and device evidence by qualified keys. Store immutable digests and receipt bytes exactly. Omit cursor leases and preserve known legacy ambiguity as evidence.

#### 14.9 Financial invariants

Check logical data and financial invariants alongside sync state. Counts alone do not establish equivalent ledger or replay history.

#### 14.10 Error handling

Use explicit incomplete, mismatched, unsupported, duplicate, generation changed, and recovery blocked outcomes. Do not report a partial restore as faithful.

#### 14.11 Integration

Integrate store-move and internal bootstrap callers. Complete backups and file moves need provider conformance at actual entry points.

#### 14.12 Migration

Keep legacy old exports usable only by explicitly compatible profiles. Do not infer complete v2 state from a legacy generic file. Protect snapshots before overriding any prior recovery point.

#### 14.13 Security and privacy

Bind operator authority and scope; keep backup and stage content protected and out of broad telemetry. Recovery must not reactivate expired leases or revoked authority.

#### 14.14 Resource management

Bound export pages and write checkpoints so interruption resumes idempotently. Stream without needing all records in memory.

#### 14.15 Implementation sequence

Finalize typed sync schema → build consistent export → implement staged import → verify manifest and generation → qualify real cutover.

#### 14.16 Verification

Plan bounded_export_is_complete_or_refuses, duplicate_records_cannot_disappear_in_comparison, export_preserves_exact_sync_receipts, and lease_is_not_restored.

#### 14.17 Acceptance criteria

D4 needs scoped provider snapshot and persistent format decisions, verified envelope/exact digest handling and observed restore gates.

#### 14.18 Outstanding decisions

No Vimbai export or restore was executed.


### Batch 399 — Protected key publication and restore continuity evidence

#### 14.1 Document identity

**Work package** Protected key publication and restore continuity evidence · P8 prerequisite for P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/adapters/database/src/dump.rs` · **Design path** `rust/crates/adapters/database/src/dump.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `5a7222bf4682b1922a239e6ee0b9a31eb70e8384` · **Review** Dump take, parse, reinstate and comparison behavior reviewed alongside earlier cover and the Batch 398 fence schema.

**Authority and responsible component** The deployment key publisher owns key commands. The protected store owns observed transaction outcomes. Export owns the signed recovery envelope.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

#### 14.2 Purpose and scope

Separate authorized key-state publication from when a backup can support recovery of protected authority and receipts. Extend the existing snapshot and restore contract rather than deriving recovery proof from a generic JSONL dump.

#### 14.3 Existing implementation

Dump::take enumerates generic kinds with per-kind caps then collects edges separately. Dump::restore reinstates each row and edge sequentially. The generic format does not carry the protected key/session/receipt tables. A clean line boundary cannot prove a complete signed snapshot. Existing comparison as sets does not establish ordered continuity.

#### 14.4 Architectural design

The deployment issuer consumes a versioned verification catalog originating from the protected writer. Mutations come from a distinct authorized publisher and use the Batch 398 lock order. Publication and recovery share scoped evidence metadata. The signing custody boundary never exports private material through the snapshot. Use the existing typed export envelope and separate proof of the latest acknowledged continuity frontier.

#### 14.5 Directory and file structure

Keep serialization and completeness validation in dump.rs and backend capture in sqlite.rs and postgres.rs. Key command validation is owned by the identity publisher to be qualified. The protected store port commits the command, redacted receipt and authority revision together in the qualified transactional domain. The store-move consumer requires explicit protected recovery integration.

#### 14.6 File-level specifications

Propose an operation `apply_key_publication(authority: AuthorizedKeyPublisher, command: KeyPublicationCommand, expected_revision: AuthorityRevision, operation: OperationIdentity) -> Result<CommittedPublication, PublicationFault>`. Operation identity is scoped by deployment/profile and binds canonical command digest to durable result. Obtain exact replay after independent authorization. Supported command intents are StageKey, ActivateIssuerKey, CloseIssuance and RevokeKey. Verification staging publishes qualified public data before signer activation. Effective issuance configuration and clocks must rule out simultaneous unapproved activation. Scope and compare-and-set are checked under policy/key fences, and adding a key also locks the catalog authority before checking absence.

#### 14.7 Behavioural contracts

A normal change creates one monotonic authority revision. Stage new material under a new kid; approval of the issuer depends on propagation to eligible verifier nodes or isolation of those not qualified. CloseIssuance fixes a cutoff once and sets a normal verification horizon under Batch 397. Revocation is irreversible, stops admission when committed and must fence all issuer releases. Commit change, revision, sanitized audit and publication receipt atomically. Promote only after committed state. A lost response resolves from the same operation identity against the writer. No external signer call while database fences are held.

Snapshot capture binds the canonical scope and schema to one backend-consistent view including key tombstones, protected sessions, tenant/Book fences, active generations and immutable receipts. Restore in isolated storage. A candidate must prove ancestry and completeness through a trusted acknowledged frontier maintained outside the restored image or by a qualified continuity mechanism independent of the target copy. Monotonic scalar comparison alone is insufficient. Confirm prior writer exclusion before switching to a new generation. Lost or contradictory evidence keeps the candidate quarantined.

#### 14.8 Data contracts

Bind deployment/profile, lineage, exact source writer generation, typed schema, acknowledged authority frontier (revision and authenticated chain identity) and per-Book active generation/receipt proof in the authenticated recovery envelope. Require equality with the frontier or verified ancestry plus complete replay through it for authority and all affected data. A successor declaring a higher revision with a divergent chain fails. Snapshot activation may require an evidence source independently managed by the same sovereign deployment. It does not require an external Vimbai service.

#### 14.9 Financial invariants

Replay and failover preserve original committed receipts, entry ordering and posted history. A pre-revocation backup cannot re-enable stale access. Simply rotating keys or invalidating sessions does not fill missing receipt or ledger history.

#### 14.10 Error handling

Return typed conflicting operation, stale revision, unknown commit, missing continuity, divergent continuity, and old writer not fenced. Partial evidence grants neither protected signing nor receipt access. Can resume verified staging by scope and digest. Require immutable previous history while reconciling an uncertain publication result.

#### 14.11 Integration

Qualify publisher and signer at the runtime composition root. DDL evolves through the planned protected migrations. Publish proof after the appropriately durable commit and acknowledge the command only after the selected continuity mechanism covers that receipt. Reconcile pending commit evidence before undertaking a destructive restore or failover. The choice of coordinated replication or separately witnessed retained evidence remains an approved deployment decision.

#### 14.12 Migration

Use authoritative consistent capture and restore to a separate target. SQLite requires a qualified backup method that captures committed WAL state. PostgreSQL failover requires verified replay and old-primary fencing. Restore protected routes only after full evidence, then validate provider and refresh runtime qualification. See [SQLite backup guidance](https://sqlite.org/backup.html) and [PostgreSQL log-shipping standby](https://www.postgresql.org/docs/current/warm-standby.html).

#### 14.13 Security and privacy

Verify recovery-envelope authority, scope and chain binding. Keep export encrypted and scoped, with least-privilege recovery access. Preserve key tombstones and accepted-revision floors. Keep private signer, factors and bearer secrets out of published evidence, including errors and receipt contents.

#### 14.14 Resource management

Use bounded snapshot chunks and stable continuation. Stream or index frontier proof rather than loading arbitrary receipt history. Use configured backup and replay budgets. Reconciliation can pause without exposing partially recovered reads or writes.

#### 14.15 Implementation sequence

Finalize command encoding, revision lineage and acknowledged-frontier proof. Specify exact provider capture and failover mechanisms. Prove publication/ack recovery and file/server restore before wiring activation to the resulting capability.

#### 14.16 Verification

Plan protected_restore_refuses_stale_snapshot, protected_restore_rejects_fork_at_higher_revision, protected_restore_key_revocation_survives_restart, protected_export_keeps_receipt_bytes, protected_publisher_replays_commit_once, and protected_failover_quarantines_old_writer. Include interruption both before and after acknowledgment.

#### 14.17 Acceptance criteria

D4 requires exact publication receipt and authenticated frontier/replay contracts and approval of the chosen continuity mechanisms. Actual migration and product recovery must produce observable proof of complete receipt history and old-writer exclusion.

#### 14.18 Outstanding decisions

Publication schema and authorization, proof format and frontier durability, approved writer fencing, and integrated recovery remain D2. Do not treat the current Dump interface or specimen as a protected recovery implementation.


### Batch 401 — Canonical per-Book retained receipt proof

#### 14.1 Document identity

**Work package** Canonical per-Book retained receipt proof · P8 prerequisite for P9

**Status and readiness** D2 integration candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/adapters/database/src/dump.rs` · **Design path** `rust/crates/adapters/database/src/dump.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `5a7222bf4682b1922a239e6ee0b9a31eb70e8384` · **Review** Generic Dump traversal and restore, v2 receipt schema and scoped recovery contracts inspected.

**Authority and responsible component** Database export owns the canonical stream. The provider certifies complete extraction from the selected snapshot.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

#### 14.2 Purpose and scope

Define the receipt proof Batch 400 needs for protected recovery. Bind validated receipts to one historical Book and generation. Entry and ledger verification, checkpoint signing and writer authorization remain separate preconditions.

#### 14.3 Existing implementation

Dump::take lists kinds under independent limits and later retrieves edges. It cannot enumerate typed sync_v2_batch. Proposed v2 storage binds the Book generation, actor/device/batch tuple, request digest, committed high water and exact response bytes. Stable lookup excludes the physical generation.

#### 14.4 Architectural design

Capture one consistent cutover view. Extract all retained receipts in exact keyset order without filtering by actor, date, currently active device or cursor. Stream canonical bytes. Authenticate the result outside the codec using independently trusted checkpoint evidence.

#### 14.5 Directory and file structure

Keep snapshot proof serialization in dump.rs or a private submodule when implementation review warrants it. SQLite and PostgreSQL adapters own snapshot and ordering. Store-move consumes proof. Add provider and export conformance in existing database test paths.

#### 14.6 File-level specifications

Propose `hash_book_receipts(header: &ValidatedBookReceiptHeader, rows: impl Iterator<Item = Result<ValidatedReceiptRow, EvidenceReadError>>) -> Result<BookReceiptProof, BookReceiptProofError>`. Header holds deployment, Book, checkpoint source generation and high water. Typed row holds exact actor/device/batch IDs, 32-byte request digest, committed high water and original nonempty receipt bytes. The adapter validates storage and physical scope before projection. Return count and digest only after verified exhaustion, with interruption emitted as an iterator error.

#### 14.7 Behavioural contracts

Hash the following bytes in order with SHA-256.

1. ASCII `vimbai.sync.book-receipts.v1`, one zero byte, framed deployment, Book and checkpoint source generation, then eight-byte big-endian Book high water.
2. For each row append byte 01, framed actor, device and batch, raw 32-byte request digest, eight-byte committed high water and framed exact receipt bytes. A frame is a four-byte unsigned big-endian count of exact bytes. ID frames are nonempty exact UTF-8. Do not parse or reserialize receipt bytes.
3. Append byte 00 and eight-byte big-endian row count. No trailing bytes. The proof digest contains 32 binary bytes.

Compare the (actor, device, batch) tuple lexicographically by unsigned UTF-8 byte sequences, independently per field. Reject equal or descending keys. Check header before consuming input. Per row return the first failure from source read, key order, committed high water beyond the header, receipt frame size, then count overflow. Increment once per accepted row. Numeric high waters and count are 0..=i64::MAX. An attested empty view emits header and footer. Row order is not sequence order. Multiple batches, including an empty push, can share high water.

#### 14.8 Data contracts

Both input sides use the original checkpoint source generation in the header. A candidate can use a different physical generation under an independently verified one-to-one mapping for this staged Book and view. Project the header only after those scope checks. Do not add generation to the stable receipt identity. Until a separately approved finite retention version, count all origin-to-capture retained receipts.

#### 14.9 Financial invariants

Bind exact receipt bytes and original command digests. Separate entry/outcome and ledger evidence must establish conservation of posted history before activation. Neither counts nor a receipt digest alone prove posted balances.

#### 14.10 Error handling

Reject malformed data, mismatched scope, out-of-order keys, impossible high water, budget or counter exhaustion and source failure. Finish no proof on read error or unverified output truncation. Preserve the isolated stage and mask scope details in generic diagnostics.

#### 14.11 Integration

Batch 400 checkpoint and store-move use this shared proof. PostgreSQL and SQLite must prove actual exact key ordering, using a matching scoped index or a separately budgeted equivalent. Read all pages from one qualified view, using the last accepted key as the exclusive continuation. End occurs only when the complete scoped range is exhausted. See [PostgreSQL collation](https://www.postgresql.org/docs/current/collation.html) and [SQLite collating sequences](https://www.sqlite.org/datatype3.html#collating_sequences).

#### 14.12 Migration

Require original typed v2 receipt data. Generic JSONL and reconstructed legacy responses cannot prove protected continuity. Refuse protected activation if evidence is incomplete. Preserve legacy exports under their current scoped contract.

#### 14.13 Security and privacy

Require authorized recovery role, authenticated checkpoint and protected artifact encoding. Never include bearer, signer, refresh or raw cursor lease data. A digest confers no access.

#### 14.14 Resource management

Hash incrementally with one previous key and bounded row bytes. Widths are protocol representation limits, with configured lower budgets. The codec does not sort or collect input. Provider keyset pagination avoids full result accumulation.

#### 14.15 Implementation sequence

Implement isolated stream first, then provider ordering and snapshot proof. Add signed checkpoint and cutover acceptance after confirming producer/consumer contracts.

#### 14.16 Verification

Plan book_proof_exact_utf8_tuple_order, book_proof_empty_view, book_proof_binds_scope_and_raw_receipt, book_proof_independent_of_page_size, book_proof_refuses_read_failure and book_proof_stage_mapping_preserves_digest. Test altered, missing and duplicated rows.

#### 14.17 Acceptance criteria

D4 applies to the isolated stream with validated inputs and definitive iterable termination. Provider extraction, authenticated checkpoint and real restore remain D2.

#### 14.18 Outstanding decisions

Snapshot binding, migration and trusted checkpoint envelope require approved contracts and actual backend tests.
