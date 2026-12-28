# Environment: `src/commercial/environmental`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../../APPLICATION-DESIGN.md).

## Purpose and scope

Energy, water, waste and emissions beside the money. The owner is `domains/environmental`.

What `_binding`, `_observation`, `_coordination` and `_completion` mean in a file name is defined once, in [Use cases](../../use_cases/mod.rs.md).

## Files

| File | What it does |
| --- | --- |
| `activity_observation.rs` | What was used or released, measured or estimated. |
| `resource_consumption_binding.rs` | Energy, water and materials, often from bills. |
| `emissions_calculation_binding.rs` | Emissions, with the factor used and its source. |
| `waste_record_binding.rs` | Waste by kind, and where it went. |
| `environmental_obligation_binding.rs` | Permits, limits and clean-up duties. |
| `environmental_cost_binding.rs` | Costs and provisions that follow. |
| `environmental_reporting_binding.rs` | Figures for a report, with how much was estimated. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- Measured and estimated amounts are never merged without giving the share of each.
- A factor has a source, a year and a place. The figure keeps all three.
- A physical quantity is not turned into money without a stated price.

## Errors

`FactorMissing(activity, year)`, `UnitMismatch`, `LimitExceeded`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| ENV-01 | Eleven bills and one estimate | Total, with one month marked estimated |
| ENV-02 | No factor for this year | `FactorMissing`; last year's not used silently |
| ENV-03 | Release above the permit | `LimitExceeded` recorded and shown |
