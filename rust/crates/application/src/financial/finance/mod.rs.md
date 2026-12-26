# Finance: `src/financial/finance`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../../APPLICATION-DESIGN.md).

## Purpose and scope

Decisions about funding and long-term choices. The owner is `domains/finance`; the arithmetic is in `calculations/capital_valuation`.

What `_binding`, `_observation`, `_coordination` and `_completion` mean in a file name is defined once, in [Use cases](../../use_cases/mod.rs.md).

## Files

| File | What it does |
| --- | --- |
| `financing_operation.rs` | Take up new funding: the loan or issue, its costs and its papers. |
| `capital_structure_binding.rs` | Debt and equity as reported now. |
| `financing_cost_binding.rs` | Interest and fees, and which period each belongs to. |
| `investment_appraisal_binding.rs` | NPV, IRR and payback for a proposal, through `calculations`. |
| `financial_scenario.rs` | A named set of assumptions run over a proposal. |
| `financial_decision_evidence.rs` | What was decided, on which figures, by whom. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- An appraisal is a forecast. It is never added to recorded figures.
- The assumptions are saved with the answer. An appraisal without them cannot be checked later.
- Choosing a proposal posts nothing. Carrying it out is a separate operation.

## Errors

`AssumptionMissing`, `CalculatorRefused`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| FNC-01 | Appraisal repeated with saved assumptions | Same figures |
| FNC-02 | Proposal accepted | Decision recorded; no journal |
| FNC-03 | Discount rate missing | `AssumptionMissing`; no default rate |
