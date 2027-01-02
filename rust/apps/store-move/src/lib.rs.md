# lib.rs design contract

## As built, 2027-01-01

A move that can be taken up again, with a receipt of counts, digests and trial balances, is in [`verified.rs`](verified.rs.md). Both receipts
now name the stores with any password taken out.

## As built, 2026-12-26

| Rule | Where tested |
| --- | --- |
| Everything arrives or the move is refused before anything is written ([dump](../../../crates/adapters/database/src/dump.rs.md)) | [`tests/working_book.rs`](../tests/working_book.rs.md) |
| A destination is empty only when it holds no record of any kind and no relationship | `a_used_book_moves_whole_and_carries_on` |

A move made before this date left out about 60 kinds of record and said it was faithful. The source was never emptied, so what was left out is still
there. The app's own change from `store.json` to its database had the same fault and kept the old file as `store.json.migrated`. Nothing brings
those records across by itself.

**Contract:** TRUST9-027 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/store-move/src/lib.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Separate source/target staging, verified parity and approved cutover authority. Protect original source until known exact result.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

StoreMoveAuthorityUnknown does not activate target. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-027-A1

Lose cutover response after possible effect: resolve exact original attempt, never open two writers. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 105 readiness rider: Separate planning and parity from routing authority

[Review scope](../../../../review/BATCH-105-MIGRATION-ACTIVATION-PACKET.md). Existing design and scoped repository observations reconciled in this migration and activation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `a5d89f852eb6ad0a34f52fadde694166acf2c89d`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Store Move owns staged copy evidence; deployment owner switches authorized routes.

**Typed input and preconditions:** MoveId, source/destination identity without credentials, Cut, KindCoverage, MappingRevision, EmptyReservation and DestinationGeneration.

**Required result:** Verify compatible capabilities and reserve logically isolated target under expected generation. Copy from one identified cut, read target back, prove full parity and return ReadyForActivation only; never switch traffic from this evidence alone.

**Failure/no-effect boundary:** Existing cutover and repeated dump do not bind one immutable cut; differences.empty is not completeness. Preserve legacy flags on compatibility path only.

**Acceptance cases (NotRun):**

- B105-01-A: Source advances from cut 100 to 101 after staging; activation cannot use proof for 100 until final covered cut is tested.
- B105-01-B: Another process changes target generation between planning and resume: no activation or extra target writes under stale reservation.


---

## Candidate 106: source-anchored implementation readiness

# Ownership

This file owns declared module wiring and exports in [`rust/apps/store-move/src/lib.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/store-move/src/lib.rs). Start at the pinned review anchor **enum Store**, line 20; an anchor is not a verified runtime effect.

# Does not own

This file does not own the business, storage, policy, or arithmetic guarantees delegated to its children. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/apps/store-move/src/lib.rs:177` (`pub struct Receipt {`): The utility defines a receipt record separately from its Store representation.

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

Reconciliation rule: Receipt metadata retains associated source and destination record identity and independent comparison evidence, and a receipt type alone cannot imply actual migration execution.

# Integration

```text
provider input or owner evidence
   ↓
rust/apps/store-move/src/lib.rs
   ↓
qualified view or downstream adapter
```

# Scalability

No semantic limit is imposed on provider result size or supported workload cardinality by this design. Existing limits remain visible compatibility behavior; meter window, output, and retry work explicitly and report a capacity or incomplete outcome.

# Determinism

Pin provider/config selection and registration ordering; reject ambiguity before exposing the composition.

# Resource safety

Bound dependency setup and startup cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Distinguish unavailable provider, unsupported shape, incomplete data and an explicit refusal.

# Serialization

Expose delegated versioned types; do not create a second serialization authority.

# Testing

File-specific proposed acceptance (NotRun): Provide a mock migration proposal record and absent verified comparison result; display proposal reference, no qualified receipt status and no actual transfer.

Check module exposure, missing/ambiguous dependency refusal, and supported provider composition. Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0594 · rust/apps/store-move/src/lib.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/store-move/src/lib.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/store-move/src/lib.rs.md)

Source Git blob: a5d89f852eb6ad0a34f52fadde694166acf2c89d. Companion SHA-256: 2ffc8e60a4630045a1ef4067dccdb7c5d606cbf1356e225c60b991a213f6a857.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/store-move/Cargo.toml): vimbai_store_move. Review type: module or composition root. Static source verified; runtime NotRun.

### Review anchors

- [enum Store, L20](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/store-move/src/lib.rs#L20)
- [fn open, L28](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/store-move/src/lib.rs#L28)
- [fn graph, L52](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/store-move/src/lib.rs#L52)

### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

---

## Reconciled contract: Store cutover and continuity receipt

> Merged unchanged from the former design overlay. It names no source revision, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.



## Store cutover and continuity receipt

### 14.1 Document identity

**Work package** Store cutover and continuity receipt · P6, P8 and P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/apps/store-move/src/lib.rs` · **Design path** `rust/apps/store-move/src/lib.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `a5d89f852eb6ad0a34f52fadde694166acf2c89d` · **Review** The cutover planner, move_all, move_guarded, Receipt projection and CLI call sites inspected.

**Authority and responsible component** Store-move owns operator workflow. Database provider and recovery authorities supply verified continuity evidence.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

### 14.2 Purpose and scope

Stage and prove a store move without suppressing acknowledged sync operations or reopening another writer on stale history.

### 14.3 Existing implementation

cutover counts from a bounded generic dump and checks destination emptiness. move_all restores then compares bounded dumps. move_guarded can allow an occupied target and carries a rehearsed label on actual move execution. Receipt includes supplied endpoints.

### 14.4 Architectural design

Use a plan/stage/verify/publish state machine. Rehearsal opens only isolated staging and cannot publish. Source writers are fenced for final snapshot with exact receipt horizon.

### 14.5 Directory and file structure

store-move orchestrates stages and evidence. Provider owns snapshots and activation. CLI owns input display and applies explicit operator intent.

### 14.6 File-level specifications

Propose CutoverPlan(identity, expected_generation, scope, destination), StageAttestation(counts,digests,history), and CutoverReceipt(redacted endpoints, verified source/destination snapshots, outcome). No credential-bearing endpoints in receipt.

### 14.7 Behavioural contracts

Validate compatibility and an isolated empty stage, obtain source fence, stage, verify full counts/digests and compare acknowledged watermark. Publish once with atomic generation transition and invalidate old cursors. If active destination accepted writes, recover forward unless equivalent source includes them.

### 14.8 Data contracts

Store verified source fence, immutable receipt evidence, active generation and durable operation identity. Preserve historical IDs, exact ledger and attachment checks under their own scopes.

### 14.9 Financial invariants

No finance loss or duplicated replay is allowed. A protective stop retains the source and the failed stage evidence. Rehearsal never writes to the live target.

### 14.10 Error handling

Return typed staged-only, continuity unknown, inconsistent, unable to fence, and committed outcomes. Retry only with the same stage identity and verified source.

### 14.11 Integration

Use approved provider configuration and source and target capabilities. Coordinate with API/runtime operator cutover, recovery and device reconnect behavior.

### 14.12 Migration

Existing legacy moves remain compatibility-scoped. Sync v2 requires full evidence manifest and qualified source/destination roles. Retain old command and receipt parsing separately where needed.

### 14.13 Security and privacy

Redact endpoint credentials. Stop old writers and prevent stale authority or replay being accepted after restore. Test operator-controlled publish separately from fixture rehearsals.

### 14.14 Resource management

Stream bounded pages and staged checkpoints, with controlled resource budgets and retryable stage failure. No destructive live merge workflow in the v2 contract.

### 14.15 Implementation sequence

Add verified provider snapshot → stage complete evidence → validate and fence → qualify live publish and rollback limits.

### 14.16 Verification

Plan rehearsal_cannot_publish, restore_behind_acknowledged_receipts_refuses_writes, endpoint_secrets_not_in_receipt, and acknowledged_batch_replays_exact_result_after_move.

### 14.17 Acceptance criteria

D4 requires actual CLI/profile, snapshots, signed or trusted operator evidence and validated failure/recovery procedure. No PR or runtime test.

### 14.18 Outstanding decisions

Source quiescence, restore authority and deployed profile are pending.


### Batch 400 — Protected checkpoint comparison and cutover

#### 14.1 Document identity

**Work package** Protected checkpoint comparison and cutover · P8 prerequisite for P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/apps/store-move/src/lib.rs` · **Design path** `rust/apps/store-move/src/lib.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `a5d89f852eb6ad0a34f52fadde694166acf2c89d` · **Review** Store-move full source, portable Book recovery architecture and generic Dump behavior reviewed.

**Authority and responsible component** Recovery owns continuity validation and staged promotion. The operator tool presents evidence and coordinates approved gates.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

#### 14.2 Purpose and scope

Define how a staged writer proves publication, key tombstone and Book replay continuity before activation. This extends the administration tool and does not change portable client Book restore.

#### 14.3 Existing implementation

move_all reads generic Dump then reinstates and compares it. Cutover counts records and edges and checks destination capability flags. Receipts contain counts, differences and timestamp. Neither path proves acknowledged protected authority or immutable replay continuity. Some legacy diagnostic fields may expose connection descriptor content.

#### 14.4 Architectural design

Separate source authenticated export, isolated staging, verified replay and writer promotion. The authoritative deployment continuity mechanism supplies a required checkpoint for exact scope from outside the target image. Treat a candidate's own statement of its latest revision as untrusted. Reverify current frontier under the cutover fence. No supported activation before old-writer exclusion.

#### 14.5 Directory and file structure

Use store-move lib.rs for staging/promotion orchestration and existing tests/cutover.rs for integration. Database dump.rs owns authenticated envelope and manifests, choose.rs owns qualified provider, and the database port owns receipt and authority proof. Redact connection descriptors in the new protected path.

#### 14.6 File-level specifications

Propose `compare_checkpoint(required: &TrustedRecoveryCheckpoint, actual: &VerifiedCandidateCheckpoint) -> Result<(), ContinuityFault>`. Operate on proofs verified by owning domains. Both include exact deployment/profile/lineage/schema, source writer generation and a catalog revision/head pair. The candidate exposes the proved head at the required revision even if later. Book evidence contains the complete authorized set at the required view and each Book's exact qualified generation, high water and digest of canonical retained receipt history. A staging digest alone is insufficient and raw backup input cannot construct these types.

#### 14.7 Behavioural contracts

Check scope tuple and source writer generation first. Reject missing or stale authority revision and wrong catalog head at the required point. Require exactly one proof for each Book at the required cutover view. Refuse extra or missing Books unless separately approved through a verified subsequent journal that changes the asserted catalog, then recapture the required view. Require matching per-Book generation, high water and retained receipt bytes digest. A later split or divergent suffix has to be validated and fenced by the authoritative replay process before promotion. Replay in isolated stage, confirm no outstanding uncertain conflicting transaction, exclude prior writer and require definitive new writer generation qualification.

#### 14.8 Data contracts

The checkpoint binds immutable receipt evidence to its qualified deployment and Book. Receipt digest owner defines the canonical ordered byte stream and complete retention range. Candidate cursor leases and unused reservations do not transfer into a new generation. Authenticated replay continuity is separate from database export completeness. Comparison does not treat larger numeric revisions as authenticity.

#### 14.9 Financial invariants

Keep sequence and earlier ledger entries immutable. If receipt or authority data is missing, keep protected routes closed and reconcile against authoritative evidence. Do not create synthetic financial events to advance a checkpoint.

#### 14.10 Error handling

Provide stale, mismatched scope, forked catalog, missing or duplicate Book, receipt divergence and incomplete fence outcomes. Publish only redacted reasons. Failed stage verification leaves the active generation intact. Reopen pending stage after restart from authenticated progress and derive all comparisons again.

#### 14.11 Integration

Use Batch 399 activation readiness only after normalized immutable result and mode-specific writer evidence. Portable offline recovery is governed by its existing client contract. A sovereign deployment can provide its own trusted proof relays, logs and custody.

#### 14.12 Migration

Treat legacy generic dumps as separately scoped records until verified, never promote solely on a matching count or equality of generic representations. Test older backup and interrupted staging. Require authorized writer replacement process when protected history is present.

#### 14.13 Security and privacy

Bind proof to schema, profile and lineage. Verify content and provenance under approved recovery authority. Protect snapshot credentials and data. No command-line flag overrides a protected failure.

#### 14.14 Resource management

Stream ordered Book and receipt evidence, apply configurable bounded work and resumable cursors and stop safely on lack of capacity. Preserve the previous verified stage and output a scoped failure.

#### 14.15 Implementation sequence

Approve per-Book receipt proof and authenticated frontier providers. Wire comparison, replay, writer exclusion and atomic promotion. Prove interruption without serving a partial stage.

#### 14.16 Verification

Plan restore_refuses_higher_fork, restore_checks_every_book_receipt, restore_already_committed_publication_replays_exactly, restore_missing_book_blocks_activation and restore_cutover_rejects_concurrent_writer. Run real PostgreSQL and file recovery scenarios for release.

#### 14.17 Acceptance criteria

D4 depends on exact signed checkpoint envelope, receipt-stream proof format, activation authority and verified provider replay. Product verification needs tests of late and lost acknowledgments, stale replica and old-writer exclusion.

#### 14.18 Outstanding decisions

Per-Book proof encoding, qualified external persistence/retention and authoritative replay adapter remain D2.


### Batch 401 — Verify per-Book receipt proof before cutover

#### 14.1 Document identity

**Work package** Verify per-Book receipt proof before cutover · P8 prerequisite for P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/apps/store-move/src/lib.rs` · **Design path** `rust/apps/store-move/src/lib.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `a5d89f852eb6ad0a34f52fadde694166acf2c89d` · **Review** Existing move_guarded, cutover and Dump comparison paths read against Batch 400.

**Authority and responsible component** Store-move coordinates staged promotion. Export owns proof bytes and continuity authority owns the trusted checkpoint.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

#### 14.2 Purpose and scope

Consume the canonical per-Book proof in protected cutover while keeping failed imports isolated.

#### 14.3 Existing implementation

Legacy move uses generic counts, a per-kind dump, reinstall and differences. It lacks authenticated replay evidence. Batch 400 requires protected scope, lineage and old-writer exclusion.

#### 14.4 Architectural design

Receive the checkpoint from the approved independent continuity owner. Restore into an isolated stage, reconcile verified replay through the required view and measure receipt proof using the shared codec. The stage never selects its own trusted reference.

#### 14.5 Directory and file structure

Use existing store-move lib.rs, database dump.rs and chooser contract, and tests/cutover.rs. Keep legacy and protected operator entry conditions explicit. Redact connection descriptors.

#### 14.6 File-level specifications

Propose `verify_book_receipt_proof(required: &TrustedBookReceiptProof, measured: &MeasuredBookReceiptProof) -> Result<(), CutoverProofError>`. First validate stage mapping and ownership. Compare version, deployment, Book, source generation and high water, then count, then digest. A staging seal binds these to the measured dataset and view.

#### 14.7 Behavioural contracts

Check the complete authorized Book set. Reject absent, extra, duplicate or misleadingly mapped Books. A later suffix requires a newly authenticated view. Stage mutation invalidates the seal. Promotion requires the authority checkpoint, other entry/ledger evidence and prior-writer exclusion. Reset cursor leases without remapping stable receipt identity.

#### 14.8 Data contracts

Each checkpoint Book includes original generation, high water, receipt count and binary digest. Binding proof carries physical stage IDs separately from the common source-generation header. High water does not substitute for count or digest.

#### 14.9 Financial invariants

Gate the writer until all continuity checks succeed. No remapping, recreation of missing receipts or edits to financial evidence occurs during proof validation.

#### 14.10 Error handling

Distinguish scope, version, completeness, count, receipt divergence and stale seal. Keep active data intact on failure. Operator output uses redacted scope and result classes.

#### 14.11 Integration

Use the previously specified trusted checkpoint and provider qualification. Counts, generic dumps and rehearsal cannot activate protected routes. Test late writes after stage verification.

#### 14.12 Migration

Keep legacy records move compatibility-scoped. Protected migration requires qualified export and isolated restore of all sources of replay evidence.

#### 14.13 Security and privacy

Authorize recovery proof submission. Exact identifier comparisons are required. No configuration flags can override proof failure under this profile.

#### 14.14 Resource management

Stream Book proofs. On budget exhaustion keep the isolated stage available and preserve current writer authority.

#### 14.15 Implementation sequence

Implement seal after codec and adapter capture. Verify checkpoint, immutable stage and prior-writer exclusion before attempting protected promotion.

#### 14.16 Verification

Plan stage_untrusted_proof_cannot_promote, stage_swapped_book_mapping_refused, stage_modified_after_measurement_refused, empty_book_proof_is_explicit and stage_recovery_preserves_original_receipt.

#### 14.17 Acceptance criteria

D4 requires authenticated checkpoint, concrete stage sealing and real backend exclusion contracts. Test fail-closed endpoints through actual operator entry.

#### 14.18 Outstanding decisions

Continue with checkpoint envelope, compliance of physical stage mechanisms and backend replay evidence.
