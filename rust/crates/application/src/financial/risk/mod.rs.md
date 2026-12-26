# Risk: `src/financial/risk`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../../APPLICATION-DESIGN.md).

## Purpose and scope

Asking for risk figures and acting on them. `domains/risk` is designed and has no code; measures are in `calculations/market_risk`.

What `_binding`, `_observation`, `_coordination` and `_completion` mean in a file name is defined once, in [Use cases](../../use_cases/mod.rs.md).

## Files

| File | What it does |
| --- | --- |
| `risk_assessment_binding.rs` | An assessment and its date. |
| `exposure_coordination.rs` | Gather exposure across customers, currencies or suppliers. |
| `scenario_coordination.rs` | Effect of a named event. |
| `sensitivity_binding.rs` | Effect of one change. |
| `stress_testing_binding.rs` | Effect of extreme conditions. |
| `mitigation_operation.rs` | An action chosen to reduce a risk, tracked to its end. |
| `risk_evidence.rs` | What the assessment was based on. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- A risk score is an opinion with a date. It never blocks a customer by itself; a rule set in the Book may.
- Every measure states its method, its confidence and the period of data used.
- A gap in the data is stated. It is not filled with an average.

## Errors

`DataInsufficient(what)`, `MethodUnavailable`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| RSK-01 | Three customers have no history | Named as not assessed |
| RSK-02 | Same data and method | Same measure |
| RSK-03 | High score, no rule in the Book | Shown; nothing blocked |
