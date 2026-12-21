# report reproduction

**Proposed / NotRun.** [Named master path, line 3314](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/reporting/REPORTING-DESIGN.md#L3314); pinned Git blob efde09e0571f5445bb897e3acf3d693efba38ab9. [Reconciled owner design](../../REPORTING-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Pin report version, original cut, calculation profile and source lineage for controlled re-render

## Ownership and preservation

Legacy report-shaped responses, render confirmations or schedule acknowledgments do not independently prove durable report creation or execution. Preserve response compatibility without upgrading its authority. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/reporting/REPORTING-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

If original cut evidence expired, return ReproductionUnavailable, not a current rerun labeled original.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


---

## Candidate 99: source-anchored implementation readiness

# Ownership

This file owns report reconstruction.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Observed pinned source `rust/crates/domains/reporting/src/automation.rs:172` (`pub fn create_template(`): The reporting owner has independent template creation and generated report operations.

Revision 54 source observation at 2187ba166dcc (blob 95236f39eedd1b4dc2c7e2c94f06050479d2aeee): The design pins version, cut, lineage and calculation profile.
Proposed protected behavior: Replay ordered facts in the pinned rendering environment, compare data digest separately from rendered bytes and do not republish.

Reconciliation rule: Retain template edition and source-cut reference alongside generated edition, allowing repeat comparison without silently applying current template revision.

# Integration

```text
authorized scoped source evidence
   ↓
report reconstruction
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

File-specific proposed acceptance (NotRun): Create synthetic template T revisions one and two; reproduction of report R pinned to one keeps that template reference and does not select the newer template.

Proposed acceptance IDs ASX11, ASX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]