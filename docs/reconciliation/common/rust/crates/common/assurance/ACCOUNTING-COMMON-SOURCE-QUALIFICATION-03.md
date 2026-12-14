# Accounting Common source qualification — Part III (Batch 205)

Pinned commit: `20489782b237c1f0b01303cb5a7a3be3f03eb7d7`. Eight source files retrieved; selected lexical references inspected, not compiler-resolved calls.

## doubtful_debts.rs

Path: `rust/crates/domains/accounting/src/doubtful_debts.rs`

Git blob: `61092bbbf86621edebf48b774bf6c572edd73ea6`. Source lines: 40,81,181.

Observed: Money import; provision interfaces.

Proposed contract and acceptance: Exact signed impairment arithmetic; recognition remains Accounting.

Status: open; no Rust execution or migration.

## exchange.rs

Path: `rust/crates/domains/accounting/src/exchange.rs`

Git blob: `e42bd492c01c6bf26602139aa5dbd83784e7f7ba`. Source lines: 13,33,51.

Observed: Money; rate-side and exchange differences interfaces.

Proposed contract and acceptance: Preserve rate orientation; reject invalid rates; policy stays Accounting.

Status: open; no Rust execution or migration.

## expenses.rs

Path: `rust/crates/domains/accounting/src/expenses.rs`

Git blob: `d46245b83ebf2a4e02fbe2fba8c5577abea58852`. Source lines: 109,128,346,391.

Observed: Money reference at 391; scope not established.

Proposed contract and acceptance: Verify production versus test scope; exact expense amounts.

Status: open; no Rust execution or migration.

## facts.rs

Path: `rust/crates/domains/accounting/src/facts.rs`

Git blob: `a695b39eb030e78d169dd4c7f938b6527d2e79a0`. Source lines: 303.

Observed: No explicit Common reference in selected scan.

Proposed contract and acceptance: Do not infer direct dependency; verify financial evidence through authoritative interfaces.

Status: open; no Rust execution or migration.

## find.rs

Path: `rust/crates/domains/accounting/src/find.rs`

Git blob: `de1be055ecc52582b15f1f61e20f5b059b2568fe`. Source lines: 41,146.

Observed: Money::parse(figure).expect; scope not established.

Proposed contract and acceptance: Verify test versus production scope; preserve exact search values; no panic on untrusted input.

Status: open; no Rust execution or migration.

## fund_accounting.rs

Path: `rust/crates/domains/accounting/src/fund_accounting.rs`

Git blob: `afdd0ac5ca8f77311c256ca206e3696d047d07b0`. Source lines: 20,27,32,106.

Observed: Money; net_assets and totals.

Proposed contract and acceptance: Conserve signed fund balances; restrictions remain Accounting.

Status: open; no Rust execution or migration.

## fx_balances.rs

Path: `rust/crates/domains/accounting/src/fx_balances.rs`

Git blob: `f9ec91124a9f9b964202d11c5eba707de0c0cf45`. Source lines: 18,69,111,328,331.

Observed: Money; error-to-zero fallbacks for outstanding_units and outstanding_carried.

Proposed contract and acceptance: Reject malformed amounts or mark incomplete; distinguish absence from zero; test one-quantum and forty-digit values.

Status: open; no Rust execution or migration.

## fx_revaluation.rs

Path: `rust/crates/domains/accounting/src/fx_revaluation.rs`

Git blob: `52a5324e518c0c23271a96daf960485a351a7658`. Source lines: 15,42,68,90.

Observed: Money; fx::difference(carried, restated).

Proposed contract and acceptance: Preserve sign orientation and exact difference; recognition stays Accounting.

Status: open; no Rust execution or migration.

## Collective boundary

Common owns Money, currency reference validation, exact ratios and allocation and typed foundational errors. Accounting owns recognition, fund restrictions, impairment, expense recognition, FX balances and revaluation policy. Ledger Core owns posting invariants. Preserve existing Money import paths and historical semantics until qualified migration. Zero accumulators are legitimate; invalid evidence must not silently become zero. No reverse dependency or new package admission. Test exact forty-digit values, signed values, one-quantum differences, invalid dates and malformed amounts in Rust before cutover.
