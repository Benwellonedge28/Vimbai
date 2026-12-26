# Treasury: `src/financial/treasury`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../../APPLICATION-DESIGN.md).

## Purpose and scope

Cash, loans and currency. The owner is `domains/treasury`.

What `_binding`, `_observation`, `_coordination` and `_completion` mean in a file name is defined once, in [Use cases](../../use_cases/mod.rs.md).

## Files

| File | What it does |
| --- | --- |
| `cash_position_query.rs` | Cash now, by account and currency, with what is not yet confirmed. |
| `liquidity_coordination.rs` | Expected cash in and out over the days ahead. |
| `debt_recognition.rs` | Record a new loan. |
| `debt_schedule_binding.rs` | Its repayment table, from `debt_management.rs`. |
| `interest_accrual.rs` | Interest for a period, whether paid or not. |
| `debt_payment_observation.rs` | A repayment, split into interest and principal. |
| `foreign_exchange_binding.rs` | The rate used, its source and its date. |
| `treasury_risk_binding.rs` | Exposure figures, by reference. |
| `treasury_reconciliation.rs` | Lender's statement against the Book. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- Currencies are never added together without a named rate and date.
- A forecast of cash is labelled as a forecast and kept apart from cash held.
- An extra repayment changes the schedule from that date on. Past rows stay as they were.
- Exchange differences are reported as differences, never absorbed (ADR-012).

## Errors

`RateMissing(currency, date)`, `ExceedsPrincipal`, `PeriodAlreadyAccrued`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| TRY-01 | Accounts in USD and ZWG, no rate set | Two figures, no total |
| TRY-02 | Interest for March accrued twice | Second is `AlreadyDone` |
| TRY-03 | Double repayment in May | Schedule changes from May |
