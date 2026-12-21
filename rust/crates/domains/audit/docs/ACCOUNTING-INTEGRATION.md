# Accounting integration

**Contract:** TRUST4-AU-05 · **Owner lane:** Audit · **Status:** Proposed; runtime verification NotRun.

**Source:** [110. Documentation structure, line 4140](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md#L4140). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Consume exact Accounting policy/snapshot and actual adjustment receipts; publish scoped findings only. Never post or close periods.

## Authority and compatibility

Audit owns assurance and evidence review; source domains own evidence facts and Ledger Core owns financial effects.

Preserve exact historical evidence and issued outcomes; revisions produce governed successors.

## Failure and recovery contract

AccountingSnapshotMismatch blocks reconciliation.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST4-AU-05-A1)

Receipt period differs from report period; do not conclude that balances agree.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


---

## Candidate 100: source-anchored implementation readiness

# Ownership

This file owns accounting evidence admission.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Observed pinned source `rust/crates/domains/audit/src/engagement.rs:127` (`pub fn list_engagements(`): The engagement list returns audit engagement records independently of accounting services.

Revision 54 source observation at 2187ba166dcc (blob e615098b8fca04e2a29efed2d52a130adc825f2d): The design delegates authoritative financial meaning to Accounting.
Proposed protected behavior: Require statement edition, policy revision and source cut plus currency/unit; do not treat recomputed amounts as issued statements.

Reconciliation rule: Keep accounting observation references separate from engagement evidence and preserve exact source cut in each reviewed reference.

# Integration

```text
authorized scoped source evidence
   ↓
accounting evidence admission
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

File-specific proposed acceptance (NotRun): Read synthetic engagement E1 containing an accounting query reference with unavailable accounting result; audit listing succeeds while account evidence remains unresolved.

Proposed acceptance IDs ASX12, ASX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]