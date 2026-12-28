# Actuarial work: `src/financial/actuarial`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../../APPLICATION-DESIGN.md).

## Purpose and scope

Asking for an actuarial figure and keeping enough to check it later. The models belong to the actuarial specialist crate, designed in `rust/crates/common/actuarial` (ADR-019) and not built.

What `_binding`, `_observation`, `_coordination` and `_completion` mean in a file name is defined once, in [Use cases](../../use_cases/mod.rs.md).

## Files

| File | What it does |
| --- | --- |
| `actuarial_request.rs` | The question: which obligation, which date, which model. |
| `model_reference.rs` | Model name and revision. |
| `assumption_snapshot.rs` | Every assumption used, fixed and hashed. |
| `valuation_context.rs` | Valuation date, population and currency. |
| `mortality_binding.rs` | The mortality table and its revision. |
| `longevity_binding.rs` | Expected improvement in life expectancy. |
| `probability_binding.rs` | Leaving, disability and claim rates. |
| `discounting_binding.rs` | The discount curve and its date. |
| `projection_coordination.rs` | Future payments year by year. |
| `sensitivity_coordination.rs` | The effect of changing one assumption. |
| `scenario_coordination.rs` | The effect of changing several together. |
| `liability_measurement_binding.rs` | The resulting figure, passed to the part that asked. |
| `actuarial_review.rs` | A qualified person accepts or refuses the result. |
| `actuarial_result_binding.rs` | The accepted result with its whole trail. |
| `actuarial_reporting.rs` | The disclosures that go with it. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- Model, table, assumptions, data date and result are saved together. Without any one of them the figure cannot be repeated.
- A result is `Unreviewed` until accepted, and cannot be posted before that.
- Personal data stays with its owner. The snapshot holds references and totals.
- A simulation records its random seed.

## Errors

`ModelUnavailable`, `AssumptionMissing(name)`, `ReviewRequired`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| ACT-01 | Repeat with the saved snapshot | Same figure |
| ACT-02 | Post an unreviewed figure | `ReviewRequired` |
| ACT-03 | Discount rate up by 1% | Difference reported, original kept |
