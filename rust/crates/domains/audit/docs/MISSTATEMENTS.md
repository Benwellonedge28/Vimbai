# Misstatements

**Contract:** TRUST3-AU-19 · **Owner lane:** Audit · **Status:** Proposed; runtime verification NotRun.

**Source:** [110. Documentation structure, line 4131](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md#L4131). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Preserve exact observed difference, source and proposed correction, applicable currency and materiality basis, receipt and status. Separate disputed and uncorrected from posted correction.

## Authority and compatibility

Audit owns engagements, findings and assurance opinions. Source domains keep their evidence, permissions and transaction authority. A published audit claim must cite the exact reviewed input revisions.

Preserve issued outcomes, working paper revisions, and source references. An amendment produces a successor, never a historical rewrite.

## Failure and recovery contract

CorrectionEvidenceMissing precludes corrected status.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST3-AU-19-A1)

A journal correction is planned but not posted; detected misstatement remains uncorrected.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


---

## Candidate 101: source-anchored implementation readiness

# Ownership

This file owns differences and correction state.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Observed pinned source `rust/crates/domains/audit/src/engagement.rs:184` (`pub fn add_finding(`): The engagement module exposes an operation for recording findings against a named engagement.

Revision 54 source observation at 2187ba166dcc (blob 85339b47302e57a43f4d7a81f2939835a4087de0): The design keeps observed difference and posted correction separate.
Proposed protected behavior: Maintain signed exact amount per currency, immutable source sides and independently verified corrections; a scheduled action is pending, never posted.

Reconciliation rule: Record misstatement observation identity independently from any later accounting correction and preserve original wording and edition in historical review.

# Integration

```text
authorized scoped source evidence
   ↓
differences and correction state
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

File-specific proposed acceptance (NotRun): Mock finding M1 with observed variance amount and no correction receipt; retain finding, display correction unknown and preserve original report edition.

Proposed acceptance IDs ASX12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]