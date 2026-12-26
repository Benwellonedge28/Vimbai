# Pensions: `src/financial/pensions`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../../APPLICATION-DESIGN.md).

## Purpose and scope

Retirement schemes the Book pays into or runs. `domains/pensions` is designed and has no code.

What `_binding`, `_observation`, `_coordination` and `_completion` mean in a file name is defined once, in [Use cases](../../use_cases/mod.rs.md).

## Files

| File | What it does |
| --- | --- |
| `membership_binding.rs` | Who belongs to which scheme, from when. |
| `contribution_coordination.rs` | Amounts from employee and employer for a pay run. |
| `benefit_coordination.rs` | Benefits due to a member. |
| `pension_obligation_binding.rs` | What a defined-benefit scheme owes, from an actuary. |
| `actuarial_valuation_binding.rs` | The valuation behind it, through `actuarial`. |
| `funding_coordination.rs` | A plan to close a shortfall. |
| `pension_reporting_binding.rs` | Disclosures. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- Contributions come from the committed pay run. They are not worked out again here.
- In a defined-contribution scheme the Book owes only the contributions. No obligation is calculated.
- A valuation is used for the date it was made for. Using it later is shown.

## Errors

`SchemeTypeUnknown`, `ValuationMissing`, `NotAMember`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| PEN-01 | Defined-contribution scheme | Contributions only; no obligation figure |
| PEN-02 | Valuation dated last year | Used, with its date shown |
| PEN-03 | Pay run corrected | Contribution corrected by the difference |
