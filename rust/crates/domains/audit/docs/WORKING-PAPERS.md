# Working papers

**Contract:** TRUST3-AU-15 · **Owner lane:** Audit · **Status:** Proposed; runtime verification NotRun.

**Source:** [110. Documentation structure, line 4122](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md#L4122). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Record preparer, purpose, procedure, evidence and conclusion. Bind review to exact revision and create a successor upon editing.

## Authority and compatibility

Audit owns engagements, findings and assurance opinions. Source domains keep their evidence, permissions and transaction authority. A published audit claim must cite the exact reviewed input revisions.

Preserve issued outcomes, working paper revisions, and source references. An amendment produces a successor, never a historical rewrite.

## Failure and recovery contract

ReviewRevisionMismatch blocks use of inherited approval.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST3-AU-15-A1)

Edit worksheet after review; approval verifies only the original version.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


---

## Candidate 100: source-anchored implementation readiness

# Ownership

This file owns private editable working paper revisions.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Observed pinned source `rust/crates/domains/audit/src/compliance.rs:272` (`pub fn version_history(`): The compliance service exposes version history separately from record creation and lineage queries.

Revision 54 source observation at 2187ba166dcc (blob b03fbd7ca82c7ac414d55756b67811f36d83f526): The design treats working papers as separate Audit artifacts.
Proposed protected behavior: Approval cites a frozen revision, concurrent edits make a successor, and sharing is unresolved until independent disclosure authorization is present.

Reconciliation rule: A working paper's draft and approved edition retain their separate predecessor references and review timestamps; current edit cannot silently supersede an approved edition.

# Integration

```text
authorized scoped source evidence
   ↓
private editable working paper revisions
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

File-specific proposed acceptance (NotRun): Mock paper revision 1 approved and revision 2 draft; list keeps both revisions and review qualification applies only to revision 1.

Proposed acceptance IDs ASX04, ASX08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]