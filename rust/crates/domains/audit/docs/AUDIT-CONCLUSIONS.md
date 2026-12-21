# Audit conclusions

**Contract:** TRUST3-AU-22 · **Owner lane:** Audit · **Status:** Proposed; runtime verification NotRun.

**Source:** [110. Documentation structure, line 4134](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md#L4134). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Aggregate approved assessments, gaps, misstatements and limitations against exact engagement and plan. Check evidence coverage per claim before issuing.

## Authority and compatibility

Audit owns engagements, findings and assurance opinions. Source domains keep their evidence, permissions and transaction authority. A published audit claim must cite the exact reviewed input revisions.

Preserve issued outcomes, working paper revisions, and source references. An amendment produces a successor, never a historical rewrite.

## Failure and recovery contract

ConclusionCoverageInsufficient blocks stronger claim than observed coverage.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST3-AU-22-A1)

An inconclusive required assertion prevents claiming all assertions passed.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


# Ownership

This file owns conclusions and their revisions.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Revision 54 source observation at 2187ba166dcc (blob ec1b830abf05ef069f06f0fbee75ec6ea44a2147): The design treats conclusions as reviewable audit records.
Proposed protected behavior: Bind conclusion digest to assertions, reviewed exceptions and evidence cut; stale optimistic revision refuses issue and leaves working notes intact.

Observed pinned source `rust/crates/domains/audit/src/engagement.rs:267` (`pub fn audit_report(`): The current report function summarizes engagement findings.

Reconciliation rule: A generated finding summary is not a final conclusion and cannot establish complete review coverage without independently qualified evidence.

# Integration

```text
authorized scoped source evidence
   ↓
conclusions and their revisions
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

File-specific proposed acceptance (NotRun): Return a summary of zero findings with one procedure unrun; conclusion remains pending and procedure count remains visible.

Proposed acceptance IDs ASX04 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
