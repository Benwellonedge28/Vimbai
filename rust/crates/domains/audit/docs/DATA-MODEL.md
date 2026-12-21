# Data model

**Contract:** TRUST3-AU-04 · **Owner lane:** Audit · **Status:** Proposed; runtime verification NotRun.

**Source:** [110. Documentation structure, line 4107](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md#L4107). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Bind engagement, assertion, procedure, evidence, finding, review and opinion IDs to scoped authorised exact revisions; publish required links with dependent record.

## Authority and compatibility

Audit owns engagements, findings and assurance opinions. Source domains keep their evidence, permissions and transaction authority. A published audit claim must cite the exact reviewed input revisions.

Preserve issued outcomes, working paper revisions, and source references. An amendment produces a successor, never a historical rewrite.

## Failure and recovery contract

ForeignScopeReference prevents cross-book association without governed scope.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST3-AU-04-A1)

Supply valid evidence ID from a different Book; no new edge commits.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


---

## Candidate 99: source-anchored implementation readiness

# Ownership

This file owns typed assurance entity identities.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Observed pinned source `rust/crates/domains/audit/src/engagement.rs:184` (`pub fn add_finding(`): The finding operation is scoped to an engagement record rather than only a report result.

Revision 54 source observation at 2187ba166dcc (blob 1098f35a3aeb2254ebd4e97009990b480c8ffff3): The design documents Audit data separately from external records.
Proposed protected behavior: Use scoped strongly typed IDs and explicit revision, effective time and recorded time; edges between owned and source objects carry both owner and cut.

Reconciliation rule: Represent findings with stable engagement reference and distinct severity, status, evidence reference and review fields, without deriving review from severity alone.

# Integration

```text
authorized scoped source evidence
   ↓
typed assurance entity identities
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

File-specific proposed acceptance (NotRun): Give two synthetic findings equal severity but different evidence statuses; preserve distinct IDs and show unresolved review only where appropriate.

Proposed acceptance IDs ASX01, ASX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]