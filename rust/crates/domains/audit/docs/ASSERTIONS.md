# Assertions

**Contract:** TRUST3-AU-10 · **Owner lane:** Audit · **Status:** Proposed; runtime verification NotRun.

**Source:** [110. Documentation structure, line 4114](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md#L4114). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Bind assertion type, exact object, period, source definition and coverage. Admit evidence only via evaluated procedures, not mere category labels.

## Authority and compatibility

Audit owns engagements, findings and assurance opinions. Source domains keep their evidence, permissions and transaction authority. A published audit claim must cite the exact reviewed input revisions.

Preserve issued outcomes, working paper revisions, and source references. An amendment produces a successor, never a historical rewrite.

## Failure and recovery contract

AssertionCoverageIncomplete leaves assertion unresolved.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST3-AU-10-A1)

Occurrence evidence alone may pass occurrence but does not establish completeness.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


# Ownership

This file owns claim definitions and evidence obligations.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Revision 54 source observation at 2187ba166dcc (blob eacfa98733be731479aefae3ffe7fdf09b8adc3a): The design defines assertion scope.
Proposed protected behavior: Key an assertion by engagement, revision and claim type; attach separate support and contradiction sets, and keep untested separate from unsupported.

Observed pinned source `rust/crates/domains/audit/src/engagement.rs:56` (`"objectives": record.get("objectives").cloned()`): The engagement projection preserves an objectives array or substitutes an empty array.

Reconciliation rule: Keep a named assertion's evidence coverage separate from an empty objectives projection, explicitly retaining unavailable assertion data.

# Integration

```text
authorized scoped source evidence
   ↓
claim definitions and evidence obligations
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

File-specific proposed acceptance (NotRun): Retrieve an engagement with missing objectives; distinguish unknown objective collection from an explicit empty list and no verified assertions.

Proposed acceptance IDs ASX04, ASX14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
