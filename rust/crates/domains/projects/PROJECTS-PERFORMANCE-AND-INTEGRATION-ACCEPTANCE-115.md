# Ownership

This file owns revision 115 Projects performance, portfolio and integration conformance proposals. Source pin: `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`. Projects remains design-only at this pin.

# Does not own

This file does not own source-of-record accounting, funding decisions, portfolio authorization, contract acceptance, inventory custody, or settlement.

# Invariants

The pinned [Budgeting implementation](../budgeting/src/appropriation_control.rs) creates an appropriation transaction record before updating the associated spent and committed values. Preserve that legacy behavior; proposed Projects contracts must not treat the existence of that transaction entry as proof the balance update completed.

# Integration

```text
qualified fixture facts and controlled fault points
   ↓
Projects performance, profile and integration conformance
   ↓
Projects implementers and verification reviewers
```

# Scalability

No semantic limit is imposed on linked initiatives or source evidence. Exercise stable pagination, independent authority outcomes, and duplicated membership at larger cardinalities.

# Determinism

Use explicit time, source edition, method and operation IDs. For arithmetic cases preserve exact unit/currency and specify where rounding is applied.

# Resource safety

Run isolated fake or test storage ports; do not produce real approvals, communications, journal entries or owner-side mutations.

# Errors

Record collection failure, unknown, inadmissible and test failure distinctly; do not label a nonexecuted test as Pass.

# Serialization

Record fixture version, pinned cut, actual backend, method and qualified outcome in acceptance logs outside the design archive.

# Testing

## Handoff qualification

In the M02 fixture exact qualified CPI is 8/9. Missing actual cost, a zero planned-value basis and incompatible currency remain explicit, distinct outcomes. All named cases below are proposed and remain NotRun; existing Rust or API behavior does not constitute qualification. Execute them only in isolated synthetic fixtures.

The owner path is design-only at the verified draft head; no crate build or feature implementation is asserted.

## M01

**NotRun.** With 10 planned, 9 observed and 7 accepted in one compatible unit, physical completion is 70%. A count obtained with a different measurement method stays a separate series.

## M02

**NotRun.** Use PV=100, EV=80, AC=90 and BAC=200 in matching currency, cuts and work scope. SV=-20, CV=-10, SPI=0.8, CPI=8/9 before approved rounding. Missing AC cannot become zero; zero PV makes SPI undefined; crossed currency is rejected before calculation.

## M03

**NotRun.** Compute a candidate finish with baseline A and propose promotion after baseline B replaces A. Keep the historical forecast at A and reject stale promotion. Neither simulating nor selecting creates a reservation or a posted entry.

## M04

**NotRun.** Give a work package a valid observed inspection but an expired required permit and an acknowledged, undecided application. Keep work eligibility blocked; record the inspection, expiry and unresolved official decision separately.

## M05

**NotRun.** Review shared-plan revision A after revision B has been saved. Keep feedback in A’s history without applying it to B. Notifications may accept the request without any proof of delivery.

## M06

**NotRun.** One accepted item is mapped into a predictive phase and an agile iteration. Report it once in consolidated performance, retain both links and require the governing approval before closing the phase.

## M07

**NotRun.** An asset installation profile has completed installation but no verified commissioning or acceptance decision. Show installed, leave commissioning/acceptance unresolved and do not create a ledger asset.

## M08

**NotRun.** The same project is in a portfolio directly and via an authorized programme. One accepted fact contributes once at a consistent period; a proposed funding decision provides zero authority for a new commitment.

## M09

**NotRun.** Manifest contains the right number of evidence rows but one references a different scope. Evidence comparison fails without exposing restricted contents or inferring posting from a checksum.

## M10

**NotRun.** Budgeting records a transaction entry then fails before aggregate update. Projects retains original operation identity, separates uncertain materialized state from confirmed result, and performs lookup or independent reconciliation before any re-submission.

## M11

**NotRun.** An inventory movement and project acceptance have equal quantity but different lot ID. Keep an owned discrepancy and route a correction proposal; do not change either source, post or mark qualified reconciliation complete.
