# Budgeting: `src/financial/budgeting`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../../APPLICATION-DESIGN.md).

## Purpose and scope

Plans and how they compare with what happened. The owner is `domains/budgeting`.

What `_binding`, `_observation`, `_coordination` and `_completion` mean in a file name is defined once, in [Use cases](../../use_cases/mod.rs.md).

## Files

| File | What it does |
| --- | --- |
| `budget_preparation.rs` | Draft from nothing, from last year or from a forecast. |
| `budget_review.rs` | Comments and changes before approval. |
| `budget_approval.rs` | Approve one exact version. |
| `budget_revision.rs` | A new version. The approved one stays readable. |
| `commitment_control_binding.rs` | Money promised but not yet spent, such as open orders. |
| `budget_actual_comparison.rs` | Budget, actual and promised, from one checkpoint. |
| `forecast_coordination.rs` | Expected result for the rest of the period. |
| `scenario_coordination.rs` | "What if" versions, kept apart from the approved one. |
| `budget_completion.rs` | The approved version covers its period, and the comparison can be produced. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- A budget never appears in the ledger.
- Going over budget warns or blocks, by the Book's setting. The choice is not made here.
- A comparison names the budget version it used.

## Errors

`BudgetExceeded(by)`, `VersionNotApproved`, `PeriodsDoNotMatch`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| BUD-01 | Order of 500.00 with 300.00 left, setting is block | `BudgetExceeded`, 200.00 |
| BUD-02 | Same, setting is warn | Goes on with a warning kept on the order |
| BUD-03 | Budget revised in June | May's comparison can still use the earlier version |
