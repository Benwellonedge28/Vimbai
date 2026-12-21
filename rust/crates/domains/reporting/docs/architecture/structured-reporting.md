# structured reporting

**Proposed / NotRun.** [Named master path, line 3312](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/reporting/REPORTING-DESIGN.md#L3312); pinned Git blob efde09e0571f5445bb897e3acf3d693efba38ab9. [Reconciled owner design](../../REPORTING-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Validate target taxonomy/version and exact typed fields before export

## Ownership and preservation

Legacy report-shaped responses, render confirmations or schedule acknowledgments do not independently prove durable report creation or execution. Preserve response compatibility without upgrading its authority. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/reporting/REPORTING-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Unknown required taxonomy element returns qualified refusal rather than silent omission.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


---

## Candidate 100: source-anchored implementation readiness

# Ownership

This file owns taxonomy and structured export.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Observed pinned source `rust/crates/domains/reporting/src/reports.rs:65` (`pub fn generate_report(payload: &Value) -> Result<Value, StoreError> {`): The generation entry point returns a report response based on supplied type and period fields.

Revision 54 source observation at 2187ba166dcc (blob b9a3cec86107cbb0a1c2e65221c80f8663753ad3): The design validates target taxonomy and typed fields before export.
Proposed protected behavior: Freeze schema digest, concept/context/units and precision; reject duplicate conflicting fact keys before export.

Reconciliation rule: Keep requested report type and actual typed schema edition independently identified for structured export; do not assert a valid taxonomy from the report type alone.

# Integration

```text
authorized scoped source evidence
   ↓
taxonomy and structured export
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

File-specific proposed acceptance (NotRun): A mock report request specifies taxonomy-labelled type but no qualified schema edition; return request metadata and structured export qualification unavailable.

Proposed acceptance IDs ASX11, ASX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]