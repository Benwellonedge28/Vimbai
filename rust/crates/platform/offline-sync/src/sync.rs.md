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
