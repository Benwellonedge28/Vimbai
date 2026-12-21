# report validation

**Proposed / NotRun.** [Named master path, line 3313](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/reporting/REPORTING-DESIGN.md#L3313); pinned Git blob efde09e0571f5445bb897e3acf3d693efba38ab9. [Reconciled owner design](../../REPORTING-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Distinguish schema integrity, arithmetic reconciliation and coverage checks in evidence report

## Ownership and preservation

Legacy report-shaped responses, render confirmations or schedule acknowledgments do not independently prove durable report creation or execution. Preserve response compatibility without upgrading its authority. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/reporting/REPORTING-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Matching totals with a missing section fails required coverage verification.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


---

## Candidate 99: source-anchored implementation readiness

# Ownership

This file owns report validation dispositions.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Observed pinned source `rust/crates/domains/reporting/src/reports.rs:65` (`pub fn generate_report(payload: &Value) -> Result<Value, StoreError> {`): The generation function admits report parameters and returns a response, not arbitrary owner evidence.

Revision 54 source observation at 2187ba166dcc (blob 5d14190ac0b89de08842d0c3f2da07d28dabecff): The design separates arithmetic, coverage and schema checks.
Proposed protected behavior: Persist check profile version and exclusions; format validity alone does not prove publication or official acceptance.

Reconciliation rule: Validate required report result fields and source provenance separately from successful response status.

# Integration

```text
authorized scoped source evidence
   ↓
report validation dispositions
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

File-specific proposed acceptance (NotRun): Provide mock report-shaped results with the same status, one with independently observed output bytes and one with no bytes; classify distinct validation outcomes.

Proposed acceptance IDs ASX11, ASX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]