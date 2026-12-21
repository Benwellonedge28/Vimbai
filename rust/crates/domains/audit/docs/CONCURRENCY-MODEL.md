# Concurrency model

**Contract:** TRUST4-AU-10 · **Owner lane:** Audit · **Status:** Proposed; runtime verification NotRun.

**Source:** [110. Documentation structure, line 4146](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md#L4146). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Require expected revision and operation identity for mutation; serialize conflicting terminal changes, permit independent scope progress.

## Authority and compatibility

Audit owns assurance and evidence review; source domains own evidence facts and Ledger Core owns financial effects.

Preserve exact historical evidence and issued outcomes; revisions produce governed successors.

## Failure and recovery contract

ConcurrentRevisionConflict leaves winning decision immutable.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST4-AU-10-A1)

Race two incompatible terminal decisions at one revision: one commit and no overwrite.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


---

## Candidate 102: source-anchored implementation readiness

# Ownership

This file owns native audit concurrency and mutation fencing.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Observed pinned source `rust/crates/domains/audit/src/engagement.rs:127` (`pub fn list_engagements(`): The engagement module exposes a collection read independently from lifecycle updates.

Revision 54 source observation at 2187ba166dcc (blob 26530c92eabcbe71886dc78f6161c8cf010d7b56): The design has a dedicated concurrency model.
Proposed protected behavior: Use Safe Rust ownership and owner storage compare-and-swap across submissions; fixed lock ordering and cancellation before durable commit, lookup afterward.

Reconciliation rule: A read-side engagement snapshot maintains exact observed edition and cut despite concurrent record revisions; mixed-cut review cannot be presented as one qualified snapshot.

# Integration

```text
authorized scoped source evidence
   ↓
native audit concurrency and mutation fencing
   ↓
qualified assurance and reporting consumers
```

# Scalability

No semantic limit is imposed on evidence units or historical editions. Charge explicit resource budgets.

# Determinism

Freeze versioned assumptions, scope, units and stable ordering.

# Resource safety

Use bounded Safe Rust and do not hold mutation locks while waiting for other owners.

# Errors

Distinguish refused, incomplete, stale, unsupported and unknown effect.

# Serialization

Bind scoped identity, typed measure and unit where relevant, exact source cut, schema version and distinct owner-proven receipts.

# Testing

File-specific proposed acceptance (NotRun): Mock response cut C1 containing engagement E1 revision one, with a concurrent edit to revision two; display consistent C1 or explicit refreshed cut C2 rather than mixing revisions.

Proposed acceptance IDs ASX05, ASX15 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]