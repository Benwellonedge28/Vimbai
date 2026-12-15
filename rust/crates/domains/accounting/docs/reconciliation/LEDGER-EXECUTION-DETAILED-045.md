# Ledger execution reconciliation 045

Source: Benwellonedge28/Vimbai, commit 2d52888d0b9532e0b9586e251aad44dc9bfca575. ledger_book.rs blob b731637df0705af6ef46e90deb17a36e310a53f0 characters 105001–115000; subsidiary_journals.rs blob 2ec9182d9e74ad57acaba8532a9bb11b6a430ba0 characters 105001–110505 (EOF). Test definitions inspected, not executed.

## Preservation and correction
- Preserve separate journal line records, entry linkage, indexed account relationships and deterministic reconstruction. Adapter atomicity and integrity require independent verification; fake graph assertions are not production proof.
- Preserve exact large amounts, rejection of unequal totals, negative, zero, double-sided and single-line journals through Ledger Core. Common owns monetary representation; no duplicated validator.
- Preserve posted-only balances and abnormal trial balance column selection. Distinguish nonexistent accounts from existing accounts with no activity; the 9999 fixture currently expects an empty result.
- Correct `the_income_statement_reads_the_period_and_hides_accounts_running_the_other_way`: signed revenue -500 and expenses -1100 yield profit 600, not zero. Existing synthetic entries are not balanced; construct valid committed fixtures with counterpart lines before asserting end-to-end results.
- Preserve balance sheet zero rows where policy requests them; do not conflate missing evidence with zero.
- Preserve inventory opening 400, movement 600, closing 1000 and stock-in 1000 less stock-out 120 equals 880. Use authoritative ledger snapshots; Inventory owns quantities and item identity. Missing inventory account is unavailable/not applicable according to evidence, not certified zero. Low-stock count without quantities is unavailable. Counted item names are not a complete inventory catalogue.
- Preserve book isolation and extend to cross-tenant access, authorization and snapshot cursors. No consumer-specific dispatch.

## Acceptance
Ledger Services owns query and reconciliation evidence, Ledger Core integrity, adapter persistence, Accounting statement semantics. Common and Calculations design contracts only; no upstream implementation inspection or modification. Remaining ledger source after 115000 and production tests outstanding.
