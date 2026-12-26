# Accounting Common source qualification — Part I (Batch 203)

Pinned commit: `20489782b237c1f0b01303cb5a7a3be3f03eb7d7`. Eight source files retrieved; selected lexical references inspected, not compiler-resolved calls.

## accruals.rs

Path: `rust/crates/domains/accounting/src/accruals.rs`

Git blob: `7ab40d83ff61a2f4c4705271742092f341391c69`. Source lines: 33,178,288–289.

Observed: Money; named_currency; day_of/date_of.

Proposed contract and acceptance: Validate currency and dates; exact recognition/reversal; accounting owns policy.

Status: open; no Rust execution or migration.

## aged_payables.rs

Path: `rust/crates/domains/accounting/src/aged_payables.rs`

Git blob: `3fef8e2e869429c3f90879d161bd04042d398a0d`. Source lines: 16–17,275,356.

Observed: days_between; Money; zero fallbacks.

Proposed contract and acceptance: Inspect fallback provenance; distinguish absence from invalid evidence; test due-date boundaries.

Status: open; no Rust execution or migration.

## aged_receivables.rs

Path: `rust/crates/domains/accounting/src/aged_receivables.rs`

Git blob: `481609d9dd466a7333b7026d89965cd94612cc61`. Source lines: 24–25,229,340–341.

Observed: days_between; Money; parse errors become zero in sorting.

Proposed contract and acceptance: Validate before sorting; propagate typed failure; preserve deterministic ordering.

Status: open; no Rust execution or migration.

## ageing.rs

Path: `rust/crates/domains/accounting/src/ageing.rs`

Git blob: `82d502fa6899e2e6645a6b677322f131e90ca148`. Source lines: 12–13.

Observed: days_between; Money.

Proposed contract and acceptance: Signed date differences, leap days, exact totals; ageing policy stays in Accounting.

Status: open; no Rust execution or migration.

## bad_debts.rs

Path: `rust/crates/domains/accounting/src/bad_debts.rs`

Git blob: `6869405c70bf1771731079bb436f81eea6e2c6ec`. Source lines: 164.

Observed: Money import; scope not established by excerpt.

Proposed contract and acceptance: Inspect import scope before production classification; exact write-off acceptance.

Status: open; no Rust execution or migration.

## balance_sheet.rs

Path: `rust/crates/domains/accounting/src/balance_sheet.rs`

Git blob: `5fcb0906191387b70830a61a4b7bcedce502d8b7`. Source lines: 21,41,187–188,202.

Observed: Money; zero accumulators.

Proposed contract and acceptance: Preserve exact totals; qualify undefined ratios; statement classification remains Accounting.

Status: open; no Rust execution or migration.

## bank_reconciliation.rs

Path: `rust/crates/domains/accounting/src/bank_reconciliation.rs`

Git blob: `eb83d71b98381be1e63e58aeea4a8fe6acb7a002`. Source lines: 23,213–214,261,285.

Observed: Money; unexplained == zero.

Proposed contract and acceptance: Test one-quantum discrepancy and incomplete evidence; equality is not proof of completeness.

Status: open; no Rust execution or migration.

## bookkeeping.rs

Path: `rust/crates/domains/accounting/src/bookkeeping.rs`

Git blob: `35ea0e2b991696f3c23ad58100208b99bb350250`. Source lines: 39,232,284,353,367,531–532,647–653.

Observed: Money; exact comparisons and accumulators.

Proposed contract and acceptance: Preserve signed balances; distinguish explicit zero fields from unknown evidence; workflows remain Accounting.

Status: open; no Rust execution or migration.

## Collective boundary

Common owns Money, currency reference validation, date arithmetic and typed foundational errors. Accounting owns recognition, ageing bands, statements, reconciliation and bookkeeping. Ledger Core owns posting invariants. Preserve existing Money import paths and historical semantics until qualified migration. Zero accumulators are legitimate; invalid evidence must not silently become zero. No reverse dependency or new package admission. Test exact forty-digit values, signed values, one-quantum differences, invalid dates and malformed amounts in Rust before cutover.
