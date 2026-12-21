# Analytics integration

**Contract:** TRUST4-AU-06 · **Owner lane:** Audit · **Status:** Proposed; runtime verification NotRun.

**Source:** [110. Documentation structure, line 4142](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md#L4142). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Pin query transform, source cut and coverage; label estimated vs measured independently of assurance grade.

## Authority and compatibility

Audit owns assurance and evidence review; source domains own evidence facts and Ledger Core owns financial effects.

Preserve exact historical evidence and issued outcomes; revisions produce governed successors.

## Failure and recovery contract

AnalyticsCoverageUnverified cannot establish complete population.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST4-AU-06-A1)

An aggregate lacks one required entity: use for investigation only and do not conclude full coverage.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


---

## Candidate 100: source-anchored implementation readiness

# Ownership

This file owns analytics signal intake.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Observed pinned source `rust/crates/domains/audit/src/sampling.rs:125` (`pub fn draw_sample(payload: &Value) -> Result<Value, String> {`): The sample calculation returns selected items from a supplied population and parameters.

Revision 54 source observation at 2187ba166dcc (blob 123e92136c015d153939f6522e632e4f37b061d7): The design provides an Analytics integration.
Proposed protected behavior: Map a ranked anomaly to a candidate referencing source cut and detector version; an unexplained model score does not enter findings automatically.

Reconciliation rule: Retain analytical dataset identity and method edition separately from audit sample membership and reviewer conclusions.

# Integration

```text
authorized scoped source evidence
   ↓
analytics signal intake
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

File-specific proposed acceptance (NotRun): A mock analytical population labelled D1 generates sample S1 with two selected IDs; an equal-size S2 from D2 cannot be substituted for S1.

Proposed acceptance IDs ASX14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]