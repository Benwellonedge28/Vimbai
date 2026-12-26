# numeric/approximation: solvers.rs, transcendental.rs and interpolation.rs

Design only. None of the three Rust files exists and every test is **NotRun**. The reconciled half added them (FC-021, FC-022 and
FC-023 in [RECONCILED-REQUIREMENTS.md](../../../RECONCILED-REQUIREMENTS.md)); one page covers them because they share one result
type and one budget.

## Purpose and scope

Provide the only general-purpose approximate mathematics in Vimbai, in decimal arithmetic. Financial Mathematics, Statistics,
Actuarial and Valuation call these instead of writing their own (DA-06, DA-07). Those crates still choose which root, curve or
model is financially right.

| File | Responsibility | Interface (names provisional) |
| --- | --- | --- |
| `transcendental.rs` | Exponential, natural logarithm and functions built from them | `evaluate_transcendental(op, x, ctx, budget) -> Result<Enclosure, NumericError>` |
| `solvers.rs` | Find a root of one continuous function inside a given bracket | `solve_root(f, bracket, policy, budget) -> Result<RootEvidence, NumericError>` |
| `interpolation.rs` | Value between known points, by a named method | `interpolate(points, x, policy, budget) -> Result<Enclosure, NumericError>` |

General optimisation, matrices and automatic derivatives are not here. They are separate conditional proposals listed in
[COMMON-DESIGN.md](../../../COMMON-DESIGN.md).

## Result

`Enclosure` is a lower and an upper decimal that are proven to contain the true answer, with the method used. It is owned by
`error_bounds.rs`. It is not a number a caller may quietly use as money: turning it into `Money` needs an explicit rounding step
through `rounding/quantization.rs`, which refuses if the two ends round to different amounts.

## Rules

- Decimal, integer and rational arithmetic only. No `f32` or `f64` anywhere, including as a first guess.
- The caller states precision, rounding and work budget. There is no hidden default precision and no global setting.
- `solvers.rs` needs a bracket whose ends give opposite signs. It returns the final bracket, never a bare "converged" flag. If the
  function has several roots it finds one inside the bracket and does not say it is the only one.
- `transcendental.rs` reduces its argument first, then sums a series, and adds the dropped tail and all rounding to its bounds.
- `interpolation.rs` needs strictly increasing points. Outside their range it refuses unless the policy names an extrapolation
  method. Linear interpolation of rationals is exact.
- Same inputs, policy and version give the same digits on every platform. Changing an algorithm needs a new version.
- Every loop charges the budget from `validation/resource_budget.rs` and can be cancelled. A stopped run returns an error, with the
  bounds reached so far only as diagnostic evidence.

Errors: `DomainError`, `NoBracket`, `DuplicatePoint`, `ExtrapolationNotAllowed`, `PrecisionNotReached`, `BudgetExhausted`,
`Cancelled`.

## Needs first

`numeric/decimal`, `numeric/fractions/rational.rs`, `numeric/precision/context.rs`, `error_bounds.rs`, `tolerance.rs`,
`validation/resource_budget.rs`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| APX-01 | exp(0) and ln(1) | exactly 1 and exactly 0 |
| APX-02 | ln(0) and ln(-1) | `DomainError` |
| APX-03 | exp(1) to 50 places | contains the published value and is no wider than asked |
| APX-04 | ln(exp(x)) for sampled x | encloses x |
| APX-05 | Root of x² − 2 in [1, 2] | encloses the square root of 2 |
| APX-06 | x² + 1 in [−1, 1] | `NoBracket` |
| APX-07 | Budget of one step | `BudgetExhausted`, never a success |
| APX-08 | Midpoint of (0, 0) and (1, 1) | exactly 1/2 |
| APX-09 | Two points with the same x | `DuplicatePoint` |
| APX-10 | x beyond the last point, no policy | `ExtrapolationNotAllowed` |
| APX-11 | Same case on two platforms | identical digits |

Expected values come from published tables or an independent calculation, never from this code.
