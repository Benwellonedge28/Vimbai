# Audit planning

**Contract:** TRUST3-AU-09 · **Owner lane:** Audit · **Status:** Proposed; runtime verification NotRun.

**Source:** [110. Documentation structure, line 4113](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md#L4113). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Compile approved objectives, assertions, procedure ordering, evidence requirements and owners. Activate one reviewed plan revision and preserve amendments separately.

## Authority and compatibility

Audit owns engagements, findings and assurance opinions. Source domains keep their evidence, permissions and transaction authority. A published audit claim must cite the exact reviewed input revisions.

Preserve issued outcomes, working paper revisions, and source references. An amendment produces a successor, never a historical rewrite.

## Failure and recovery contract

StalePlanRevision prevents evidence collection under unapproved amendment.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST3-AU-09-A1)

Approve revision 3 and attempt start against draft 4; collection does not begin.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


# Ownership

This file owns plan editions and objectives.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Revision 54 source observation at 2187ba166dcc (blob 04baf8a72a0898b7f294184fe96e0c7e8a3ff9bb): The design describes planning separately from fieldwork.
Proposed protected behavior: Freeze scope, assurance level, cut policy and procedures at approval; material plan changes invalidate unfinished work except explicitly reusable evidence.

Observed pinned source `rust/crates/domains/audit/src/compliance.rs:418` (`pub fn plan_audit(payload: &Value) -> Value {`): The audit module exposes planning separately from report generation.

Reconciliation rule: Bind planned work item identity and plan edition to its proposed period; planned work cannot imply a completed procedure.

# Integration

```text
authorized scoped source evidence
   ↓
plan editions and objectives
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

File-specific proposed acceptance (NotRun): Plan item P1 for a synthetic period then revise its planned date. Preserve previous edition and show both completion states unobserved.

Proposed acceptance IDs ASX01, ASX04 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
