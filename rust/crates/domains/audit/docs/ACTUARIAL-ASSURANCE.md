# Actuarial assurance

**Contract:** TRUST3-AU-18 · **Owner lane:** Audit · **Status:** Proposed; runtime verification NotRun.

**Source:** [110. Documentation structure, line 4130](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md#L4130). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Bind model edition, scenario, assumptions, units, cut and independently reviewed outputs. Delegate numerical derivation to qualified upstream owner.

## Authority and compatibility

Audit owns engagements, findings and assurance opinions. Source domains keep their evidence, permissions and transaction authority. A published audit claim must cite the exact reviewed input revisions.

Preserve issued outcomes, working paper revisions, and source references. An amendment produces a successor, never a historical rewrite.

## Failure and recovery contract

IncompatibleAssumptionSet means reported outputs cannot be compared as equivalent.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST3-AU-18-A1)

Different discount assumption revision keeps the finding unresolved rather than reusing prior review.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


---

## Candidate 101: source-anchored implementation readiness

# Ownership

This file owns actuarial estimate review.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Observed pinned source `rust/crates/domains/audit/src/engagement.rs:267` (`pub fn audit_report(`): The audit report function summarizes an engagement and its findings, not actuarial source data.

Revision 54 source observation at 2187ba166dcc (blob 6162f104edf5ea3774ae2a5e036757cb0b4c1420): The design defines an actuarial assurance seam.
Proposed protected behavior: Bind estimate inputs, valuation date, method version and scoped assumption disclosures; preserve the original estimate without asserting settlement.

Reconciliation rule: Keep external actuarial-result reference and related audit observation separately identifiable, with exact source cut and unavailable evidence explicit.

# Integration

```text
authorized scoped source evidence
   ↓
actuarial estimate review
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

File-specific proposed acceptance (NotRun): Mock an engagement finding referencing an actuarial report ID with no corresponding observed data; report finding retained, actuarial evidence unavailable and no assurance qualification.

Proposed acceptance IDs ASX14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]