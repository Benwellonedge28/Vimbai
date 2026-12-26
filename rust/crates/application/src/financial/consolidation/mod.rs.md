# Consolidation: `src/financial/consolidation`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../../APPLICATION-DESIGN.md).

## Purpose and scope

One set of accounts for a group of Books. The arithmetic is in `calculations/group_accounting`; matching is in `domains/accounting/src/intercompany.rs`.

What `_binding`, `_observation`, `_coordination` and `_completion` mean in a file name is defined once, in [Use cases](../../use_cases/mod.rs.md).

## Files

| File | What it does |
| --- | --- |
| `consolidation_request.rs` | Which group, which date, which currency. |
| `reporting_scope_binding.rs` | Which Books are in the group on that date, and why. |
| `ownership_binding.rs` | The share held in each. |
| `currency_translation_binding.rs` | Rates for balances and for income, with their dates. |
| `intercompany_matching.rs` | Pair what one Book owes with what the other is owed. |
| `elimination_binding.rs` | Remove the pairs. |
| `noncontrolling_interest_binding.rs` | The share that belongs to others. |
| `consolidation_adjustment.rs` | Adjustments that exist only in the group accounts. |
| `consolidation_completion.rs` | Balanced, with differences listed. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- No source Book is written to. Adjustments live with the group.
- The person must be allowed to read every Book in scope. If one is refused, there is no group report, because leaving it out quietly would be wrong.
- An unmatched difference is shown as a line. It is not spread.
- A Book bought in June contributes from June.

## Errors

`BookNotReadable`, `PeriodsDiffer(book)`, `RateMissing`, `Unmatched(amount)`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| CSO-01 | A says 100.00, B says 98.00 | 98.00 removed, 2.00 shown |
| CSO-02 | No access to one subsidiary | Refused; no part result |
| CSO-03 | Source Books compared before and after | Unchanged |
| CSO-04 | 80% owned | 20% shown as belonging to others |
