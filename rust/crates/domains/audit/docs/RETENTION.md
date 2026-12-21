# Retention

**Contract:** TRUST4-AU-04 · **Owner lane:** Audit · **Status:** Proposed; runtime verification NotRun.

**Source:** [110. Documentation structure, line 4139](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md#L4139). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Calculate disposition per class and recheck holds and dependent opinions at erasure boundary. Distinguish approved, attempted and verified removal.

## Authority and compatibility

Audit owns assurance and evidence review; source domains own evidence facts and Ledger Core owns financial effects.

Preserve exact historical evidence and issued outcomes; revisions produce governed successors.

## Failure and recovery contract

RetentionDispositionBlocked preserves evidence and logs safe reason.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST4-AU-04-A1)

Hold arrives after queueing purge but before final check; data survives.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


---

## Candidate 101: source-anchored implementation readiness

# Ownership

This file owns hold-aware disposition.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Observed pinned source `rust/crates/domains/audit/src/compliance.rs:272` (`pub fn version_history(`): Compliance version history is a distinct owner retrieval operation for historical records.

Revision 54 source observation at 2187ba166dcc (blob 1bb826821877648d879691a4654cfa8b234b4cc1): The companion rechecks holds at disposition and distinguishes verified removal.
Proposed protected behavior: Use expected hold generation and policy version at final deletion fence; per-copy observations mark incomplete until all required owners report disposition.

Reconciliation rule: Retain historical version reference and disposition metadata separately from any retention-review decision or expiry estimate; unavailable history is not evidence of deletion.

# Integration

```text
authorized scoped source evidence
   ↓
hold-aware disposition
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

File-specific proposed acceptance (NotRun): Given a mock history containing revisions one and three without revision two, preserve observed versions and mark revision two unknown, not affirmatively removed.

Proposed acceptance IDs ASX09 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]