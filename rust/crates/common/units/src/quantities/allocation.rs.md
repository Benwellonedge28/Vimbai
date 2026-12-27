# quantities/allocation.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Shares of a quantity in whole steps that are together exactly the quantity. What is left over goes to the shares that lost the most, and between equals to the first.

| Rule | Where it is tested |
| --- | --- |
| Three shares of one metre are one metre | `the_shares_are_together_the_whole` |
| What cannot be shared is refused | `what_cannot_be_shared_is_refused` |

Design only. The Rust file does not exist and every test is **NotRun**. Required by FC-177 in
[RECONCILED-REQUIREMENTS.md](../../RECONCILED-REQUIREMENTS.md). The master design had no file for it.

## Purpose and scope

Split a quantity into shares that add back to it exactly, such as 10 kg over three stores in steps of 1 g. Stock movements and costs belong to
Inventory and Costing.

## Interface (names provisional)

`allocate_quantity(total, weights, step, budget) -> Result<QuantityShares, UnitsError>`

`QuantityShares` holds one quantity per recipient in the order given, and the part of the total smaller than one step, if there is one.

## Rules

- The caller names the step and its unit. There is no default. Things counted in whole pieces use a step of one.
- Convert the total to steps exactly, hand the whole number of steps to Common's `monetary/allocation/remainder.rs`, and convert back. There is
  no second splitting method here.
- Ties go by recipient id, so listing the recipients in another order gives the same shares.
- What does not fill a step is returned as a remainder. It is never dropped or added to a share.
- Weights may not be negative. All-zero weights are an error unless the caller asked for an even split.
- A temperature reading, or any other quantity with an offset scale, cannot be split.

Errors: `IncompatibleUnits`, `InvalidStep`, `InvalidWeights`, `NotDivisible`, `BudgetExhausted`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| QAL-01 | 1 m over 1, 1, 1 in steps of 1 cm | 34, 33 and 33 cm |
| QAL-02 | -2 pieces over 1, 1, 1 | -1, -1, 0 |
| QAL-03 | 5 pieces over 1, 1, 1 | 2, 2, 1 |
| QAL-04 | 1.005 kg over 1, 1 in steps of 10 g | 500 g each, 5 g remainder |
| QAL-05 | A step in litres for a total in kilograms | `IncompatibleUnits` |
| QAL-06 | 20 °C over two | `NotDivisible` |
| QAL-07 | Recipients listed in another order | the same share for each recipient |
