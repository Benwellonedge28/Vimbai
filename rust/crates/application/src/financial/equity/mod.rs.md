# Equity: `src/financial/equity`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../../APPLICATION-DESIGN.md).

## Purpose and scope

Money put in and paid out by owners. The owner is `domains/equity`.

What `_binding`, `_observation`, `_coordination` and `_completion` mean in a file name is defined once, in [Use cases](../../use_cases/mod.rs.md).

## Files

| File | What it does |
| --- | --- |
| `capital_contribution.rs` | An owner puts in money or another asset. |
| `capital_reduction.rs` | Capital returned or cancelled, after the approvals the law requires. |
| `distribution_coordination.rs` | Declare, then pay, a dividend or drawing. Two dates and two entries. |
| `retained_earnings_binding.rs` | Profit kept, as Accounting reports it. |
| `equity_instrument_binding.rs` | The class of share or interest concerned. |
| `equity_reconciliation.rs` | The share register against the ledger's equity accounts. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- Declaring a dividend creates a debt to the owners. Paying it settles that debt.
- A distribution larger than what may be distributed is refused, using the Book's legal form as set in its data.
- Assets contributed in kind need a value and evidence for it.

## Errors

`ExceedsDistributable`, `ApprovalRequired`, `ValuationMissing`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| EQU-01 | Dividend declared in June, paid in August | Two entries; a debt in between |
| EQU-02 | Dividend above distributable profit | `ExceedsDistributable` |
| EQU-03 | Register shows 1,000 shares, ledger equals 900 | Gap reported, neither changed |
