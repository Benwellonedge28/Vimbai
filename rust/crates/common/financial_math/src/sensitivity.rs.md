# sensitivity.rs

Design only. The Rust file does not exist and every test is **NotRun**. Required by FC-320 in
[RECONCILED-REQUIREMENTS.md](../RECONCILED-REQUIREMENTS.md). The master design had no file for it.

## Purpose and scope

Say how much a financial result changes when one of its inputs changes: for example, how a bond's present value moves with its yield
(duration), and how that movement itself changes (convexity). Only results this crate calculates are covered.

Valuation has its own `sensitivity/` for whole valuation models and what-if scenarios. It calls this file for the discounting part. Option
Greeks belong to Valuation. A general derivative engine is not approved and is not built here.

## Interface (names provisional)

- `present_value_slope(flows, rate, convention, ctx, budget) -> Result<Sensitivity, FinancialMathError>`: exact formula.
- `finite_difference(calculation, input, step, ctx, budget) -> Result<Sensitivity, FinancialMathError>`: for results with no formula.

`Sensitivity` holds the value or its proven bounds, its unit (for example "money per 1.00 of rate"), the input and step used, the method and
its version.

## Rules

- Use the formula when there is one. It is exact for whole periods.
- A finite difference states its step and is always marked as an estimate. It is never reported as the slope.
- At a kink, such as a rate floor, the slope differs on each side. Return both one-sided results, or refuse. Never average them.
- Decimal and fraction arithmetic from Common only. Do not round before returning.
- Dollar duration, duration and modified duration are different numbers with different units, so each has its own name.
- Every loop charges the caller's budget. A stopped run is an error.

Errors: `RateOutsideDomain`, `Discontinuity`, `UnboundedError`, `MixedCurrency`, `BudgetExhausted`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| SEN-01 | y = 3x + 2, x from 4 to 5 | 3 |
| SEN-02 | 110 due in one year at 10% | present value 100, slope -1000/11 per 1.00 of rate |
| SEN-03 | The same flow, modified duration | 10/11 |
| SEN-04 | max(x, 0) at 0 | both one-sided slopes, 0 and 1, or `Discontinuity` |
| SEN-05 | Rate of -100% | `RateOutsideDomain` |
| SEN-06 | Budget too small for the flows | `BudgetExhausted`, no partial figure |
