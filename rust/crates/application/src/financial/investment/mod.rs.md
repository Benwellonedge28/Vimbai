# Investments: `src/financial/investment`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../../APPLICATION-DESIGN.md).

## Purpose and scope

Shares, bonds and other holdings. `domains/investment` is designed and has no code.

What `_binding`, `_observation`, `_coordination` and `_completion` mean in a file name is defined once, in [Use cases](../../use_cases/mod.rs.md).

## Files

| File | What it does |
| --- | --- |
| `investment_acquisition.rs` | Buy or receive a holding, with its cost and fees. |
| `instrument_reference_binding.rs` | Which instrument, by its market identifier. |
| `portfolio_operation.rs` | An act on several holdings together. |
| `valuation_binding.rs` | Price, source and time. |
| `income_recognition.rs` | Dividends, interest and bonus shares. |
| `impairment_binding.rs` | A lasting fall in value, as Accounting judges it. |
| `investment_disposal.rs` | Sell or lose, with the cost method the Book chose. |
| `risk_binding.rs` | Risk figures, by reference. |
| `investment_reconciliation.rs` | Broker's statement against the Book. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- A price has an age. An old price is shown as old.
- Whether a change in value goes to profit or to equity is Accounting's decision, from the holding's classification.
- A share split changes quantity and cost per share. It is not income.

## Errors

`PriceUnavailable`, `CostMethodMissing`, `QuantityExceedsHolding`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| IVS-01 | Sell 60 bought in two lots | Cost by the Book's method, stated in the result |
| IVS-02 | Two-for-one split | Double the quantity, same total cost, no income |
| IVS-03 | Last price is ten days old | Value shown with that date |
