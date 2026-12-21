# Audit procedures

**Contract:** TRUST3-AU-14 · **Owner lane:** Audit · **Status:** Proposed; runtime verification NotRun.

**Source:** [110. Documentation structure, line 4118](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md#L4118). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Execute immutable procedure revision against authorized exact inputs. Return committed evidence references and Complete, Partial or Inconclusive.

## Authority and compatibility

Audit owns engagements, findings and assurance opinions. Source domains keep their evidence, permissions and transaction authority. A published audit claim must cite the exact reviewed input revisions.

Preserve issued outcomes, working paper revisions, and source references. An amendment produces a successor, never a historical rewrite.

## Failure and recovery contract

PinnedInputUnavailable prevents a complete result.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST3-AU-14-A1)

Provider disconnects during collection; incomplete evidence is retained with coverage grade, no pass.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


---

## Candidate 99: source-anchored implementation readiness

# Ownership

This file owns procedure execution evidence.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Observed pinned source `rust/crates/domains/audit/src/sampling.rs:125` (`pub fn draw_sample(payload: &Value) -> Result<Value, String> {`): The sampling module receives a population and parameters and returns a draw result separately from engagement records.

Revision 54 source observation at 2187ba166dcc (blob 561f658722d7f2b99f2937731ef6ea8063e792b5): The design defines procedures separate from findings.
Proposed protected behavior: Record plan edition, expected source population, procedure version and outcome; partial completion only counts as partial, never an implicit pass.

Reconciliation rule: Record a procedure's exact method and sample identities and separate sample draw completion from review of evidence for each selected item.

# Integration

```text
authorized scoped source evidence
   ↓
procedure execution evidence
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

File-specific proposed acceptance (NotRun): For sample entries S1 and S2, attach review evidence only for S1; sample size remains two, completed evidence checks one and procedure completion remains pending.

Proposed acceptance IDs ASX01, ASX07 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]