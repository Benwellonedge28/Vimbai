# Accounting Common source qualification — Part II (Batch 204)

Pinned commit: `20489782b237c1f0b01303cb5a7a3be3f03eb7d7`. Eight source files retrieved; selected lexical references inspected, not compiler-resolved calls.

## cash_flow.rs

Path: `rust/crates/domains/accounting/src/cash_flow.rs`

Git blob: `b5dc9f0871c5f64dc31e134ab3bf1403dcb8df5f`. Source lines: 14,22,98,151.

Observed: Money; JSON as_f64 with zero fallback.

Proposed contract and acceptance: Lossless decimal ingestion; reject invalid input; test forty-digit values and one-quantum differences.

Status: open; no Rust execution or migration.

## cash_flow_schedule.rs

Path: `rust/crates/domains/accounting/src/cash_flow_schedule.rs`

Git blob: `a72949d9a81225838ed6cc4fc8b383d80999034c`. Source lines: 23,55–60,72.

Observed: Money; absent outflow padded with zero.

Proposed contract and acceptance: Qualify explicit padding policy; distinguish missing evidence from intentional padding; test unequal lengths.

Status: open; no Rust execution or migration.

## cashbook.rs

Path: `rust/crates/domains/accounting/src/cashbook.rs`

Git blob: `8e98c1e6add281662bbd5816cf65f3da6ed21677`. Source lines: 27,307,427,444,848.

Observed: Money import; entry and position interfaces.

Proposed contract and acceptance: Preserve exact signed balances; verify posting and voiding through authoritative owners.

Status: open; no Rust execution or migration.

## chart.rs

Path: `rust/crates/domains/accounting/src/chart.rs`

Git blob: `89dd720a678bd1a762a932e4afd01690a7390c31`. Source lines: 255,272,284.

Observed: No explicit Common reference in selected scan.

Proposed contract and acceptance: Keep chart policy in Accounting; no invented dependency.

Status: open; no Rust execution or migration.

## company_accounting.rs

Path: `rust/crates/domains/accounting/src/company_accounting.rs`

Git blob: `f56f0f93defb59bef11e718227414676a5c76279`. Source lines: 35,752,805,809,821.

Observed: Money; shareholder register as_f64.

Proposed contract and acceptance: Qualify ownership quantities and ratios; exact proportional distribution; inspect fallback provenance.

Status: open; no Rust execution or migration.

## departments.rs

Path: `rust/crates/domains/accounting/src/departments.rs`

Git blob: `2a63eb1888a7938d9a2ace7de585a711fdcc91dc`. Source lines: 39,273,377,768.

Observed: Money; percentage as_f64 with default.

Proposed contract and acceptance: Reject invalid percentages; exact weights and residual conservation; distinguish missing from zero.

Status: open; no Rust execution or migration.

## depreciation.rs

Path: `rust/crates/domains/accounting/src/depreciation.rs`

Git blob: `8ec58c8f229b71fc9bf9186a4fcfa673663b2f91`. Source lines: 26,299,380,407.

Observed: Money import; depreciation posting interfaces.

Proposed contract and acceptance: Qualify exact arithmetic and residual conservation; recognition stays Accounting, asset lifecycle stays Assets.

Status: open; no Rust execution or migration.

## document_currency.rs

Path: `rust/crates/domains/accounting/src/document_currency.rs`

Git blob: `4a0b0007dbbc04595fa753aba4e47c830df93bc1`. Source lines: 13,49,63,74.

Observed: Money; named_currency; exchange_rate; literal one parse fallback.

Proposed contract and acceptance: Validate currency and positive rates; exact identity rate; preserve explicit conversion errors.

Status: open; no Rust execution or migration.

## Collective boundary

Common owns Money, currency reference validation, exact ratios and allocation and typed foundational errors. Accounting owns recognition, cash-flow statements, chart policy, shareholder and departmental accounting. Ledger Core owns posting invariants. Preserve existing Money import paths and historical semantics until qualified migration. Zero accumulators are legitimate; invalid evidence must not silently become zero. No reverse dependency or new package admission. Test exact forty-digit values, signed values, one-quantum differences, invalid dates and malformed amounts in Rust before cutover.
