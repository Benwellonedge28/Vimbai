# Accounting Common source qualification VI — Batch 208

Pinned commit `20489782b237c1f0b01303cb5a7a3be3f03eb7d7`. Selected lexical evidence, not compiler-resolved usage. Common design frozen; no new provider contracts admitted.

## taxes.rs

Path: `rust/crates/domains/accounting/src/taxes.rs`

Git blob: `d3f16760b78d8f5818cd7df7d0d7e31c1afd9f1d`. Source lines: 20,139,262,300,478,525,676,939.

Observed: Money; tax configuration and computation declarations. Import precedes test declaration.

Consumer acceptance: Use existing exact Money, qualified rate and rounding contracts; statutory rules stay with taxation/regulatory authorities. Test invalid rates, signed adjustments, rounding residual and edition applicability.

Status: open; no Rust execution.

## trading_account.rs

Path: `rust/crates/domains/accounting/src/trading_account.rs`

Git blob: `06721c1c7279e54b3affa0a2e18608cbfcef2a8e`. Source lines: 15,77,126,151,160.

Observed: Money; generate/list/get declarations. Import precedes test declaration.

Consumer acceptance: Test exact signed revenue and cost totals, forty-digit values and gross profit; incomplete evidence must not become zero. Accounting owns statement classification.

Status: open; no Rust execution.

## year_end_close.rs

Path: `rust/crates/domains/accounting/src/year_end_close.rs`

Git blob: `647de253e1163580812aed6d39754cbb8cb97703`. Source lines: 30,69,242,272.

Observed: Money; close_year and list_closed_years declarations. Import precedes test declaration.

Consumer acceptance: Test balanced closing entries, duplicate retry, failed commit recovery, historical immutability and reporting without closing. Accounting owns orchestration; Ledger Core owns posting invariants.

Status: open; no Rust execution.

## Collective inventory checkpoint

All 43 declared module names from the previously retrieved crate root are represented once in the six qualification documents. This is module-file lexical coverage only, not complete call graph, test coverage or compatibility certification. Existing Common provider contracts must be resolved and implementation availability verified before cutover. Unavailable providers are blockers for separate review, not permission to redesign. Preserve historical bytes, reject invalid evidence, and keep reporting independent of closing.
