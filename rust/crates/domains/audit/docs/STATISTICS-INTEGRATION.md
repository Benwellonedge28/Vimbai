# Statistics integration

**Contract:** TRUST4-AU-07 · **Owner lane:** Audit · **Status:** Proposed; runtime verification NotRun.

**Source:** [110. Documentation structure, line 4143](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md#L4143). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Submit sealed population and approved method to qualified statistics owner. Retain method edition, uncertainty, result and execution disposition.

## Authority and compatibility

Audit owns assurance and evidence review; source domains own evidence facts and Ledger Core owns financial effects.

Preserve exact historical evidence and issued outcomes; revisions produce governed successors.

## Failure and recovery contract

StatisticalMethodUnavailable cannot be replaced with unapproved approximation.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST4-AU-07-A1)

Qualified exact method unavailable and approximate mode not admitted: no sample result certified.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


# Ownership

This file owns statistical method input and interpretation.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Revision 54 source observation at 2187ba166dcc (blob 9be0a143fb0aaba8bea575572d5921bfb6bb62c8): The design defines Statistics integration for Audit.
Proposed protected behavior: Retain estimator and assumptions, report the finite population and eligibility; generalization interval is unavailable when method conditions are unmet.

Observed pinned source `rust/crates/domains/audit/src/sampling.rs:125` (`pub fn draw_sample(payload: &Value) -> Result<Value, String> {`): An owner-local draw function currently accepts an input and returns a result.

Reconciliation rule: Record statistical method edition and requested population cut in any delegated result; retain unanswered or unavailable delegated result without substituting local success.

# Integration

```text
authorized scoped source evidence
   ↓
statistical method input and interpretation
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

File-specific proposed acceptance (NotRun): Pass two request IDs with same population and different method edition; one mock statistics result unavailable, the other returned; only the latter gets a result reference.

Proposed acceptance IDs ASX02, ASX14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
