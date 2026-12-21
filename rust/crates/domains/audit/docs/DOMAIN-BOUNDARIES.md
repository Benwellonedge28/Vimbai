# Domain boundaries

**Contract:** TRUST3-AU-02 · **Owner lane:** Audit · **Status:** Proposed; runtime verification NotRun.

**Source:** [110. Documentation structure, line 4105](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md#L4105). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Audit owns assessment, findings and opinion; Accounting owns classifications and adjustments, Ledger Core postings, Security protected decisions. Link cross-domain outcomes by exact receipts.

## Authority and compatibility

Audit owns engagements, findings and assurance opinions. Source domains keep their evidence, permissions and transaction authority. A published audit claim must cite the exact reviewed input revisions.

Preserve issued outcomes, working paper revisions, and source references. An amendment produces a successor, never a historical rewrite.

## Failure and recovery contract

NonAuthoritativeSource cannot post on behalf of source.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST3-AU-02-A1)

Import discrepancy: Audit records linked finding, not a posted correction.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


---

## Candidate 100: source-anchored implementation readiness

# Ownership

This file owns cross-crate authority assignment.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Observed pinned source `rust/crates/domains/audit/src/lib.rs:14` (`pub mod engagement;`): The audit crate names an engagement module as a separate owner of engagement records.

Revision 54 source observation at 2187ba166dcc (blob b131094b051ee36b35a732d2cdaadc5254e37d22): The design records explicit domain boundaries.
Proposed protected behavior: Audit issues opinions, Compliance tracks obligations and remediation, Security governs protected access, and Reporting publishes editions; authorize mutations only at their owner.

Reconciliation rule: Keep audit observations distinct from independent financial operation receipts; the engagement module cannot supply ownership merely from a corroborating value.

# Integration

```text
authorized scoped source evidence
   ↓
cross-crate authority assignment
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

File-specific proposed acceptance (NotRun): A synthetic engagement record with amount 100 and an unrelated account entry of 100 remains an audit record, with separate account identity and unresolved linkage.

Proposed acceptance IDs ASX08, ASX11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]