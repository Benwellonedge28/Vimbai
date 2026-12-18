# scheduling model

**Proposed / NotRun.** [Named master path, line 3309](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/reporting/REPORTING-DESIGN.md#L3309); pinned Git blob efde09e0571f5445bb897e3acf3d693efba38ab9. [Reconciled owner design](../../REPORTING-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Persist schedule version, zone and exposure policy; derive one stable occurrence key per qualified window

## Ownership and preservation

Legacy report-shaped responses, render confirmations or schedule acknowledgments do not independently prove durable report creation or execution. Preserve response compatibility without upgrading its authority. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/reporting/REPORTING-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Worker restart during schedule boundary creates at most one generation per admitted occurrence.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.
