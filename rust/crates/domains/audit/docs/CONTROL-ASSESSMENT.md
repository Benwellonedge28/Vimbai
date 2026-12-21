# Control assessment

**Contract:** TRUST3-AU-13 · **Owner lane:** Audit · **Status:** Proposed; runtime verification NotRun.

**Source:** [110. Documentation structure, line 4117](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md#L4117). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Pin objective, control owner, tested period, design test and operating test separately. Store exceptions and reviewer decision for each dimension.

## Authority and compatibility

Audit owns engagements, findings and assurance opinions. Source domains keep their evidence, permissions and transaction authority. A published audit claim must cite the exact reviewed input revisions.

Preserve issued outcomes, working paper revisions, and source references. An amendment produces a successor, never a historical rewrite.

## Failure and recovery contract

InsufficientOperatingEvidence cannot establish operation.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST3-AU-13-A1)

Policy exists with no operating evidence; design assessment may qualify, operating effectiveness does not.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


---

## Candidate 100: source-anchored implementation readiness

# Ownership

This file owns assessment binding and evidence quality.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Observed pinned source `rust/crates/domains/audit/src/engagement.rs:267` (`pub fn audit_report(`): The audit report entry point summarizes engagement records separately from other owner operations.

Revision 54 source observation at 2187ba166dcc (blob 52d5963e55a92d25d3d42c958ecd150c60a54989): The design separates control assessment from engagement-wide opinions.
Proposed protected behavior: Distinguish existence, design effectiveness and operating effectiveness rather than copying one result across all three; snapshot population and evidence class.

Reconciliation rule: A control observation records control ID, criterion edition and observed result independently of the audit finding rollup.

# Integration

```text
authorized scoped source evidence
   ↓
assessment binding and evidence quality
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

File-specific proposed acceptance (NotRun): Supply two synthetic control observations, one assessed and one pending; report one control result and pending coverage, even when finding count is zero.

Proposed acceptance IDs ASX07, ASX14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]