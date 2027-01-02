# sync.rs

**Contract:** TRUST5-115 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/offline-sync/src/sync.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Coordinate admitted staged operations, monotone stage-specific progress and replay through exact original identity. Transport completion is not application.

## Boundary

Offline Sync owns staging and progress; domain owners confirm protected or financial effects.

## Failure

OwnerOutcomeUnknown retains intent and requires reconciliation before a different attempt.

## Acceptance fixture TRUST5-115-A1

Disconnect after owner commit and before caller receipt; restore and confirm original receipt and one effect.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.


## Batch 101 readiness rider: Exact scope and inert profile

[Review scope](../../../../../review/BATCH-101-READINESS-DEPTH.md). Source-path identity: pinned blob `0cdf819f18d2d3b6d4271f3543609cdae732451d`. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Offline Sync stages evidence; product policy qualifies Book capability; journal owners decide financial effects.

**Typed input and preconditions:** TenantBook, OriginDeviceGeneration, CapabilityRev, ScopedDraftKey, CurrentGrant.

**Required result:** Reauthorize reply and upload separately, preserving old shared Book tier API and draft identity.

**Failure/no-effect boundary:** Unsupported or ambiguous capability leaves queued and never downgrades into journal staging.

**Acceptance cases (NotRun):**

- B101-13-A: An unsupported Hustle peer sends no payload on existing journal route.
- B101-13-B: Revocation before offer keeps draft local and preserves historical source scope.


## Batch 105 readiness rider: Replay by original scoped offline delivery identity

[Review scope](../../../../../review/BATCH-105-MIGRATION-ACTIVATION-PACKET.md). Existing design and scoped repository observations reconciled in this migration and activation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `0cdf819f18d2d3b6d4271f3543609cdae732451d`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Offline Sync owns delivery; ledger owns durable financial effects.

**Typed input and preconditions:** BookId, DeviceId, EntryId, CiphertextDigest, EnrollmentRevision, prior accepted receipt and current auth..

**Required result:** After current authorization, identical scoped retry returns original delivery result without adding a new sequence or implying posting.

**Failure/no-effect boundary:** Changed bytes conflict. Revoked enrollment prevents admission and disclosure of protected prior result.

**Acceptance cases (NotRun):**

- B105-16-A: Same key/bytes after lost reply preserves one sequence and one delivery receipt.
- B105-16-B: Changed bytes or revoked enrollment never creates new sequence or post.


## Transport ingest receipt versus durable owner result

### Ownership

This file owns scoped replica acceptance and owner-result lookup binding.

### Does not own

This file does not own authoritative domain writes or confirming a posting without owner receipt.

### Invariants

Legacy push_entries counts repeated IDs to avoid duplicate storage. Qualified push binds exact staged operation and original ID to requester/device and Book scope; identical duplicate returns previous status, changed payload conflicts. Accepted delivery may be pending application indefinitely and may never be projected as posted without matching owner receipt.

### Integration

~~~text
Device submission and independently qualified domain result
   ↓
Transport ingest receipt versus durable owner result
   ↓
Replica view and original-operation reconciliation
~~~

### Scalability

Bound replica pages with exact processed coverage, never count an incomplete page as fully applied.

### Determinism

Freeze original scoped identity, operation revision and related owner receipt cut across retries.

### Resource safety

Refresh device and authority at admission; keep provisional effect separate from qualified status.

### Errors

ReplayPayloadConflict, OwnerResultUnknown, ScopeChanged.

### Serialization

Submission and owner-operation IDs, transport and effect states, applicable source cut and receipt link.

### Testing

**Proposed; NotRun.** Owner applies once then drops reply. Lookup original result once; transport ACK alone remains staged or accepted, not posted.

---

## Reconciled contract: Encrypted device sync and durable receipts

> Merged unchanged from the former design overlay. It names no source revision, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.



## Encrypted device sync and durable receipts

### 14.1 Document identity

**Work package** Encrypted device sync and durable receipts · P2, P8, P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/platform/offline-sync/src/sync.rs` · **Design path** `rust/crates/platform/offline-sync/src/sync.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `ea996eb9aaff9298c74f884108f014077bc2f890` · **Review** Book membership, device register, push, pull, audit and related architecture contracts read. Remaining source areas inventoried.

**Authority and responsible component** Offline-sync owns encrypted operation replication and standalone device workflows. Tenancy owns membership, store owns durability and ledger-core owns posting.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

### 14.2 Purpose and scope

Own device sync protocol, ordered ciphertext replication and higher-level adapter integration. Govern invite/key and device eligibility through their specific authority contracts.

### 14.3 Existing implementation

push_entries returns for an empty or unrecognized entries array before its member_of check. It loads existing entries, deduplicates by ID without comparing content, and applies plan, entry/version/cursor and audit writes separately. pull_entries loads gathers then sorts Book records and truncates. member_of is distinct from canonical organisation access.

### 14.4 Architectural design

Use one resolved authenticated Book/devices context, a validated wire envelope, and atomic versioned batch commit. Add indexed read snapshots and receipt-based recovery in line with Book sync at scale.

### 14.5 Directory and file structure

sync.rs owns business orchestration and wire compatibility. conflict.rs owns planning. Tenancy owns membership and store applies revisions/cursors. Flutter data caller and real sync-server process tests qualify integration.

### 14.6 File-level specifications

Propose submit(auth, operation, VerifiedSyncBatch) -> Result<SyncReceipt, SyncError>, resolve_receipt(auth, operation), and page(auth, start, snapshot, budget). Private constructors bind validated ciphertext envelopes and authenticated device context.

### 14.7 Behavioural contracts

Authorize before reading any Book result even for empty batches. Validate batch and resource limits, decode duplicates by scoped ID and digest, plan against consistent snapshot inside write fence, assign one monotonic Book sequence per novel entry, and commit entries/versions/cursor/security evidence/receipt together. A failed batch yields no partial mutation. Preserve matching retries without new versions. Pull stable sequence within an authenticated high-water snapshot.

### 14.8 Data contracts

Keep distinct operation ID, scoped entry ID, ciphertext digest, accepted revision and durable sequence. Authorized metadata is parsed by version; client time is display evidence rather than ordered authority. Distinguish trusted stored watermark from per-device applied cursor.

### 14.9 Financial invariants

Offline application checks ledger rules and conflicts. Replication does not create journal effects itself. Preserve canonical signatures, exact amounts and audit chain as opaque material requires.

### 14.10 Error handling

Return invalid wire, denied membership/device, unknown envelope, conflicted replay, capacity, unavailable and ambiguous commit distinctly. On uncertain result ask the authoritative receipt store before retry. No unauthorized Book sequence disclosure.

### 14.11 Integration

Map API paths and hosted/local/sync profiles, then coordinate Flutter queue acknowledgment and resume. Avoid cycle with tenancy, which currently consumes offline-sync read helpers.

### 14.12 Migration

Identify existing duplicates/inconsistent sequences under verified snapshots. Preserve history and require approved reconciliation before enabling unique constraints. Keep compatible legacy fields with bounded v1 projection during migration.

### 14.13 Security and privacy

Keep keys off the sync server where profile specifies ciphertext-only, authenticate envelope metadata, validate actor/Book/device revision and enforce expiry and revocation. Authorized reads do not reveal key material or foreign Book metadata.

### 14.14 Resource management

Bound work and traffic by configured bytes, operations, per-device concurrency and page size. Use indexed sequence reads and avoid whole Book scans. Lease or expire snapshots, never skip undelivered entries.

### 14.15 Implementation sequence

Resolve membership abstraction and envelope format → build pure conflict planner and atomic provider → implement device operations and pagination → migrate compatible API and Flutter consumers → rehearse interrupted batches.

### 14.16 Verification

Plan unauthorized_empty_batch_does_not_read_book, same_id_changed_digest_conflicts, crash_after_entry_insertion_rolls_back_batch, two_writers_keep_monotonic_sequence, and resume_cursor_records_only_local_durable_entries.

### 14.17 Acceptance criteria

D4 needs approval of envelope and scope/receipt contracts, complete source and consumer reconciliation, and provider test harness specification. Acceptance requires real provider and process equality with durable restart evidence.

### 14.18 Outstanding decisions

Complete invite/key enrollment, metadata and Book administration paths. Confirm which receipt/status fields clients rely on. No runtime tests or freeze.


### Batch 389 — Book lifecycle, key authority and sync integration

#### 14.1 Document identity

**Work package** Book lifecycle, key authority and sync integration · P2, P6, P8 and P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/platform/offline-sync/src/sync.rs` · **Design path** `rust/crates/platform/offline-sync/src/sync.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `ea996eb9aaff9298c74f884108f014077bc2f890` · **Review** Book lifecycle, invitations, keys, metadata, audit, defaults, device and entry paths reviewed across Batches 387–389.

**Authority and responsible component** Offline sync owns its commands. Tenancy owns membership authority and the database owns transactional storage.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

#### 14.2 Purpose and scope

Preserve Book identity and valid device operations while applying the owner-approved membership policy and durable v2 feed.

#### 14.3 Existing implementation

create_book writes Book, owner, optional wrap and audit separately. invite_member writes invitation and wrapped material separately; accept_invite marks active before key delivery. Generic metadata and wrapped key rows share the same kind. delete_book uses separate lookups and deletes. list_books can skip failed reads. Push/pull findings from Batch 387 still apply.

#### 14.4 Architectural design

Use separate typed operations for Book administration, device key provisioning and encrypted feed. An attached Book is visible through owning-organisation membership; a standalone invitation can only change standalone membership. No detachment.

#### 14.5 Directory and file structure

Keep Book and sync orchestration here, selection in tenancy, validation/fingerprinting in the agreed wire layer and storage fencing in a semantic provider.

#### 14.6 File-level specifications

Add semantic handlers with a qualified Book and verified action context, plus distinct create, invite, accept, rewrap, revoke, update metadata, push, pull and retire-empty-book requests. Keep legacy signatures until supported callers migrate.

#### 14.7 Behavioural contracts

Create Book, initial authority and audit in one transaction. A standalone invite only accepts eligible target and verified key envelope, and acceptance checks invite revision and target. Key reissue never changes the role. Attached Book key access requires an authorised organisation member and separate eligible device. A pending invite may be visible as an invitation only. Revocation and new key delivery advance authority under one fence.

#### 14.8 Data contracts

Use server-issued IDs, typed lifecycle states, separately bound wraps by Book/key version/subject/device and exact revision and audit ordinals. Legacy row names remain during migration. Namespace protected key records outside generic user metadata. Use trusted monotonic metadata order rather than a client-supplied timestamp for incremental cursors.

#### 14.9 Financial invariants

Empty Book retirement is separately authorized and must prove no durable financial or sync history within the transaction. Preserve past posted state and audit evidence. Entry replication does not confer journal posting rights.

#### 14.10 Error handling

Classify unknown Book separately from unavailable store internally. Use masked external responses and stable errors for scope, stale invitation, missing key, unknown commit, corrupt history and prohibited retirement.

#### 14.11 Integration

Use authoritative snapshot reader, common action gate and sync provider semantic transaction. Consumers include API records, local runtime, sync server and Flutter. Preserve approved legacy routes until explicit cutover.

#### 14.12 Migration

Inventory legacy memberships, key wraps and metadata, old invites and deletion history. Do not import standalone grants into organisation membership automatically. Verify loss impact first. Stage old/new row widths and maintain protected audit continuity.

#### 14.13 Security and privacy

Use approved verified envelope providers. Generic metadata cannot list or replace protected wraps. Revalidate scoped membership and device on wrap reads. Review legacy key migration and data retention separately.

#### 14.14 Resource management

Use scoped indexed reads, config budgets, explicit conflicting change results and resumable migrations. No scans for current revision on routine commands.

#### 14.15 Implementation sequence

Settle storage-neutral membership projection → introduce protected wrap and lifecycle types → implement atomic and revisioned commands → migrate clients with scoped recovery evidence.

#### 14.16 Verification

Test standalone_invite_cannot_grant_org_book_access, generic_metadata_does_not_read_key_wraps, key_reissue_preserves_role, empty_book_retirement_is_fenced_against_new_history and audit_failure_cannot_commit_mutation.

#### 14.17 Acceptance criteria

D4 requires deployed key profile, complete membership propagation, exact migration DDL and provider transaction tests in addition to the entry contract.

#### 14.18 Outstanding decisions

Existing metadata test advances time monotonically and does not establish arbitration for an older timestamp arriving later. Historical key migration, attached Book action mapping and rollout qualification remain open.


### Batch 401 — Protected continuation and replay after restore

#### 14.1 Document identity

**Work package** Protected continuation and replay after restore · P8 and P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/platform/offline-sync/src/sync.rs` · **Design path** `rust/crates/platform/offline-sync/src/sync.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `ea996eb9aaff9298c74f884108f014077bc2f890` · **Review** Legacy push_entries, device and membership checks, and retry tests inspected.

**Authority and responsible component** Offline sync owns replay semantics. The provider owns definitive lookup and effects. Tenancy owns current authorization.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

#### 14.2 Purpose and scope

Specify protected operation continuation after writer replacement with exact batch identity.

#### 14.3 Existing implementation

Legacy push_entries deduplicates by observed entry IDs and constructs its response from current Book sequence. An empty payload returns before membership and device checks in this function. It cannot support v2 retained receipt proof.

#### 14.4 Architectural design

Require registered v2 route and current generation authority before any receipt lookup. Include key, session, membership and device checks. Writer continuity qualification controls whether a missing row is definitive.

#### 14.5 Directory and file structure

Use sync.rs with the existing provider port design. API records and tenancy compose verified evidence. Device runtime qualification stays at its existing boundary.

#### 14.6 File-level specifications

A private `AuthorizedReplayResolution` distinguishes ExactReceipt(bytes), OperationConflict, DefinitivelyAbsent and Unavailable. The last two distinguish a qualified absence from stale or unverified lookup.

#### 14.7 Behavioural contracts

Retry the original scope and batch identity with the same canonical request fingerprint. Exact replay emits original bytes with no new sequence or event. Divergence refuses. Unknown absence blocks execution. Definitive absence can continue as a push only inside the same qualified transaction; a status read never applies a batch. A new generation invalidates old cursors. Resume from the client's committed applied watermark.

#### 14.8 Data contracts

Preserve original bytes and stable deployment, Book, actor, device and batch values. Do not regenerate responses from current Book state.

#### 14.9 Financial invariants

No duplicate or synthetic financial effects on retry. Preserve sequence and historical outcomes across writer replacement.

#### 14.10 Error handling

Mask denied receipt existence. Report unavailable for stale or unqualified writers. Treat corrupted stored outcome as scoped integrity failure and keep it out of responses.

#### 14.11 Integration

Do not use generic idempotency middleware or its receipt as protected authority. Use the same transaction, state and current authorization for direct and mounted execution.

#### 14.12 Migration

Older generic exporters cannot qualify v2 protected receipt continuity. Require staged activation and renewed authorization.

#### 14.13 Security and privacy

Recheck organisation membership for attached Books and current device status before disclosure. No stale replica, cache or raw signed claims authorize receipt disclosure.

#### 14.14 Resource management

Use indexed single-scope lookup, bounded configured retries and response budgets. Do not scan all prior receipts on live requests.

#### 14.15 Implementation sequence

Close checkpoint and provider contracts, then wire protected runtime and verify end-to-end replay.

#### 14.16 Verification

Plan protected_restored_exact_replay, protected_missing_receipt_on_unqualified_stage, protected_changed_digest_never_executes and protected_revoked_member_no_receipt.

#### 14.17 Acceptance criteria

D4 requires checkpoint and actual provider/ingress integration contracts. Product tests must observe exact receipt bytes and unchanged sequence on replay.

#### 14.18 Outstanding decisions

Live capability, storage and rollout remain D2.

## As built, 2027-01-02

`push_entries` takes a per-Book turn in the process before it reads what the Book holds, stores each entry under a record id made from the Book and the entry id (`entry_record_id`), and numbers new entries from the highest sequence already given out rather than only the Book's counter. Before this, eight sync cycles sending one entry at the same moment stored it up to five times. `rust/apps/api-server/tests/offline_work_is_sent_once.rs` covers a lost answer, a resend with new work on top, eight racing cycles and a second device reusing an id.

Still open: two API processes on one Postgres store can number two different entries alike, because the turn is per process. The record id stops the same entry being stored twice across processes; a Book-wide lock in the store would close the numbering too.
