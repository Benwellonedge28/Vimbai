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

---

## Reconciled contract: Offline conflict planning and version fencing

> Merged unchanged from the former design overlay. It names no source revision, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.



## Offline conflict planning and version fencing

### 14.1 Document identity

**Work package** Offline conflict planning and version fencing · P2, P8, P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/platform/offline-sync/src/conflict.rs` · **Design path** `rust/crates/platform/offline-sync/src/conflict.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `479d8e8f36288a81b9a90d0cb122c6dbf5a5a213` · **Review** Complete conflict.rs and sync push caller read

**Authority and responsible component** Offline-sync owns encrypted operation replication and standalone device workflows. Tenancy owns membership, store owns durability and ledger-core owns posting.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

### 14.2 Purpose and scope

Own deterministic version compatibility and compatible nonfinancial loss declarations. Persistence executes the approved plan under one fence.

### 14.3 Existing implementation

Claim.parse uses a numeric helper then casts to i64. held picks the first matching row. plan uses the first matching entry from a running vector, although later transitions append to it. The current two-change test does not cover a third version for the same key. advance performs a separate upsert. Unmatched version for a listed lossy family can take the fallback even if the claimed version is ahead.

### 14.4 Architectural design

Use a validated claim and a keyed latest planned state under a scoped snapshot. Resolve conflict eligibility from verified versioned family/type metadata. Approve lossy behavior only for registered nonfinancial records whose transition contract permits it.

### 14.5 Directory and file structure

conflict.rs owns typed claims and pure planning. sync.rs owns authenticated protocol and storage submission. Provider owns unique revision rows and atomic commit.

### 14.6 File-level specifications

Propose parse_claim(payload) -> Result<Option<Claim>, InvalidClaim> and plan(snapshot, claims, budget) -> Result<BatchPlan, ConflictError>. Claims carry typed key, unsigned revision and declared operation. An opaque authenticated append is a separate action.

### 14.7 Behavioural contracts

Iterate input in order, resolve each key from the latest planned revision or scoped snapshot, compare exact canonical integers, and use checked increment for accepted transitions. Future revisions conflict. A stale claim in a permitted family requires explicit evidence of loss and cannot suppress the accepted transition. Replace staged state on each accepted claim. Return a conflict without a committable plan when any required transition fails.

### 14.8 Data contracts

Distinguish missing claim from declared malformed claim. A present version must be a validated nonnegative integer within the approved wire/backend range. Absence never defaults to zero on a declared claim. Record row uniqueness covers Book and complete logical key.

### 14.9 Financial invariants

Financial and immutable families cannot be overwritten by stale synchronization. Unknown family does not gain lossy behavior. Typed conflict metadata does not equal journal authority.

### 14.10 Error handling

Return invalid claim, malformed current record, duplicate current row, conflict, exhausted version and budget failure distinctly. Unsupported or corrupt state remains unavailable. Authorized device responses may name a bounded opaque key and versions.

### 14.11 Integration

Commit claims, versions, entries, sequence and audit through a single sync transaction, with expected state checked inside the storage fence. Full online/offline paths share the proposal. Resolve unknown commit through durable receipt.

### 14.12 Migration

Inventory duplicate and malformed version records, old coercions and approximate timestamps. Preserve old bytes for audit and accept a strict revision only after resolution. Keep the current allowlist as compatibility evidence rather than automatically authorizing every deployment record type.

### 14.13 Security and privacy

Validate cryptographic binding between versioned envelope, operation/record class and encrypted payload. Activity logs exclude payload contents and secret identifiers. Require authenticated Book and device context before reading versions.

### 14.14 Resource management

Use indexed lookup and one latest state per distinct key. Account by request byte, entry, key and comparison budgets. Check arithmetic before forming the write plan.

### 14.15 Implementation sequence

Define strict claim and exact revision semantics → implement pure staged planner → integrate atomic acceptance → migrate existing conflict records → qualify concurrency.

### 14.16 Verification

Plan third_consecutive_claim_observes_the_second, future_version_is_never_lossy, malformed_version_is_not_zero, overflow_rejects_batch, and stale_financial_version_never_publishes.

### 14.17 Acceptance criteria

D4 requires final checked wire format, typed family authority and storage fencing. Acceptance requires no partial mutations on any conflict and deterministic complete results for repeated keys.

### 14.18 Outstanding decisions

Agree which nonfinancial families permit declared loss and how signed envelopes establish type. No runtime tests or freeze.
