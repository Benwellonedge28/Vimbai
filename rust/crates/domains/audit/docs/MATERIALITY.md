# Materiality

**Contract:** TRUST3-AU-11 · **Owner lane:** Audit · **Status:** Proposed; runtime verification NotRun.

**Source:** [110. Documentation structure, line 4115](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md#L4115). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Pin benchmark, exact currency and precision, methodology, rounding and qualitative overrides. Save rule revision and exact calculation evidence.

## Authority and compatibility

Audit owns engagements, findings and assurance opinions. Source domains keep their evidence, permissions and transaction authority. A published audit claim must cite the exact reviewed input revisions.

Preserve issued outcomes, working paper revisions, and source references. An amendment produces a successor, never a historical rewrite.

## Failure and recovery contract

IncompatibleMaterialityBasis refuses cross-currency comparison without approved conversion.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST3-AU-11-A1)

A different-currency amount with no governed FX evidence is not compared at parity.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


---

## Candidate 101: source-anchored implementation readiness

# Ownership

This file owns materiality basis applied to findings.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Observed pinned source `rust/crates/domains/audit/src/sampling.rs:41` (`pub fn sample_size(`): The sampling module offers a sample-size calculation separately from reporting or conclusions.

Revision 54 source observation at 2187ba166dcc (blob e43fd1ebc168fdc9a798aa9485ea872adbde3911): The design handles materiality separately from findings.
Proposed protected behavior: Pin exact threshold and base, qualitative exceptions and currency policy; rounding does not change boundary decisions; track aggregate and item effects separately.

Reconciliation rule: Retain materiality input record edition and sample basis as distinct evidence; a numerical sample size cannot substantiate selected valuation basis or review outcome.

# Integration

```text
authorized scoped source evidence
   ↓
materiality basis applied to findings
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

File-specific proposed acceptance (NotRun): Use two mock sampling requests with equal output size but differing materiality input references; preserve both provenance records, no reviewed materiality claim.

Proposed acceptance IDs ASX12, ASX14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]