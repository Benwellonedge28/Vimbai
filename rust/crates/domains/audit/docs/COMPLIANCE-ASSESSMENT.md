# Compliance assessment

**Contract:** TRUST3-AU-16 · **Owner lane:** Audit · **Status:** Proposed; runtime verification NotRun.

**Source:** [110. Documentation structure, line 4128](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md#L4128). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Evaluate exact framework edition, criterion, evidence window and reviewer; return Supported, Exception, NotApplicable or Unassessed with scoped reasons.

## Authority and compatibility

Audit owns engagements, findings and assurance opinions. Source domains keep their evidence, permissions and transaction authority. A published audit claim must cite the exact reviewed input revisions.

Preserve issued outcomes, working paper revisions, and source references. An amendment produces a successor, never a historical rewrite.

## Failure and recovery contract

CriterionVersionUnavailable maps to Unassessed, not another edition.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST3-AU-16-A1)

Obsolete criterion absent under approved edition cannot borrow a newer definition or imply compliance.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


---

## Candidate 101: source-anchored implementation readiness

# Ownership

This file owns use of internal compliance assessments.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Observed pinned source `rust/crates/domains/audit/src/engagement.rs:267` (`pub fn audit_report(`): The audit report function supplies a summary of observed finding statuses.

Revision 54 source observation at 2187ba166dcc (blob b9fe4be9b078f63be9bd02b7875f31cf00bb5be8): The design distinguishes compliance assessment from Audit authority.
Proposed protected behavior: Cite control rule revision, valid time and scope; a proven control outcome does not generalize to an unrelated jurisdiction or rule version.

Reconciliation rule: Compliance assessment metadata must identify criterion edition and observed check outcome independently from aggregate finding count; no external compliance approval is inferred.

# Integration

```text
authorized scoped source evidence
   ↓
use of internal compliance assessments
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

File-specific proposed acceptance (NotRun): Synthetic report contains one recorded criterion observation with no review conclusion, even though findings summary is empty; assessment remains unresolved.

Proposed acceptance IDs ASX07, ASX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]