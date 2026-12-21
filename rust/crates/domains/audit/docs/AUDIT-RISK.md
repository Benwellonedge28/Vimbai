# Audit risk

**Contract:** TRUST3-AU-12 · **Owner lane:** Audit · **Status:** Proposed; runtime verification NotRun.

**Source:** [110. Documentation structure, line 4116](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md#L4116). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Bind scoped risk inputs and method revision. Distinguish inherent risk, assessed controls and residual risk; omit no mandatory input silently.

## Authority and compatibility

Audit owns engagements, findings and assurance opinions. Source domains keep their evidence, permissions and transaction authority. A published audit claim must cite the exact reviewed input revisions.

Preserve issued outcomes, working paper revisions, and source references. An amendment produces a successor, never a historical rewrite.

## Failure and recovery contract

MissingRiskInput keeps residual risk unresolved.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST3-AU-12-A1)

Withhold control evidence for high-risk assertion; residual risk never defaults to low.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


---

## Candidate 101: source-anchored implementation readiness

# Ownership

This file owns engagement risk judgments.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Observed pinned source `rust/crates/domains/audit/src/sampling.rs:61` (`pub fn band(risk: u32) -> &'static str {`): The sampling module contains a separate risk-band classification function accepting a numerical input.

Revision 54 source observation at 2187ba166dcc (blob 2c0b9dc9abb453548cd85128fa9197b4976db4c4): The design separates audit risk assessment from other assurance functions.
Proposed protected behavior: Retain method version, named risks and rationale; unsupported and missing values reduce assessment coverage rather than defaulting to low risk.

Reconciliation rule: Preserve supplied assessment identity and band classification as separate observation fields; a classification alone is not a completed risk review.

# Integration

```text
authorized scoped source evidence
   ↓
engagement risk judgments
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

File-specific proposed acceptance (NotRun): Given two synthetic risk assessment entries with same input and classified band but distinct IDs, retain both; review remains unqualified without independent review evidence.

Proposed acceptance IDs ASX14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]