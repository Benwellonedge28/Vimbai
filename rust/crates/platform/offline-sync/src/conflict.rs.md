# conflict.rs

**Contract:** TRUST5-113 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/offline-sync/src/conflict.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Propose a pure conflict classification over original scoped intent, declared basis and versioned evidence. Resolution remains an owner-approved separate operation; never infer final state from timestamps.

## Boundary

Offline Sync owns staging and progress; domain owners confirm protected or financial effects.

## Failure

ConflictBasisUnavailable classifies unresolved without persistence effect.

## Acceptance fixture TRUST5-113-A1

Swap arrival order of two concurrent same-scope intents and verify the same unresolved classification.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.


## Batch 101 readiness rider: Versioned conflict evidence

[Review scope](../../../../../review/BATCH-101-READINESS-DEPTH.md). Source-path identity: pinned blob `479d8e8f36288a81b9a90d0cb122c6dbf5a5a213`. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Conflict planning is separate from authorized business effect.

**Typed input and preconditions:** OriginalScopedKey, CanonicalPayloadDigest, ExpectedBasis, AuthoritativeCut.

**Required result:** Classify conflict under canonical evidence independent of network order; current authorization required for resolution.

**Failure/no-effect boundary:** Unknown cut cannot be terminal no-effect; moved owner effect cannot be guessed from conflict label.

**Acceptance cases (NotRun):**

- B101-14-A: Reverse arrival order and verify same evidence classification.
- B101-14-B: No earlier fence and replica miss returns Unknown, not rejection.


## Batch 105 readiness rider: Preserve stale-write policy across migration

[Review scope](../../../../../review/BATCH-105-MIGRATION-ACTIVATION-PACKET.md). Existing design and scoped repository observations reconciled in this migration and activation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `479d8e8f36288a81b9a90d0cb122c6dbf5a5a213`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Offline Sync owns typed conflict disposition; domain approves safe merge families.

**Typed input and preconditions:** OpaqueRecordId, Family, DeclarationVersion, actual base, PolicyRevision and device epoch..

**Required result:** Retain original conflicts and domain-approved low-impact draft/note policy. Ledger-like updates use precondition refusal rather than write-order dominance.

**Failure/no-effect boundary:** Missing versions or ambiguous family leave data unchanged; don't resolve from restoration clock.

**Acceptance cases (NotRun):**

- B105-17-A: Eligible note stale revision follows explicit configured policy and records decision.
- B105-17-B: Stale ledger family at same revision refuses; original immutable operation remains.


## Recoverable conflicting offline edits

### Ownership

This file owns classifying conflicting proposals and preserving actionable evidence.

### Does not own

This file does not own deciding the domain result or merging financial operations.

### Invariants

Legacy plan permits configured last-write-wins families and runs batch versions in sequence. For protected records do not apply overwrite on conflict; retain both scoped proposed revisions and their exact common predecessor. Consecutive same-device changes may be linked only if authority and versions qualify. Explicit owner resolution references both proposals and produces new committed result independently.

### Integration

~~~text
Same-scope draft versions and expected owner predecessor
   ↓
Recoverable conflicting offline edits
   ↓
Conflict review and owner resolution
~~~

### Scalability

Page retained conflicting branches and prevent batch invariants from inferring omitted proposals.

### Determinism

Pin record family policy, expected revision and exact draft IDs; arrival order cannot authorize a losing write.

### Resource safety

Preserve both candidates with current read controls and use conditional apply at the domain owner only.

### Errors

ConflictNeedsReview, ProposalScopeMismatch, StalePredecessor.

### Serialization

Book and record ID, selected family policy, candidate/predecessor IDs and resolution state.

### Testing

**Proposed; NotRun.** Two protected edits from version 7 propose different amounts. Retain both pending and no qualified side effect until explicit authorized resolution.
