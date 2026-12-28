# Collective Accounting consumer reconciliation — Batch 209

Pinned evidence commit: `20489782b237c1f0b01303cb5a7a3be3f03eb7d7`. Archive-based consolidation of six prior source qualification documents; no fresh repository retrieval. Common and Ledger Core design frozen. No provider admission.

## Decision and implementation gates

A: consumer correction using existing result/option handling; confirm signatures and caller error mapping before implementation. B: mixed migration; inspect current provider and wire contracts, qualify existing designed capabilities before cutover. C: scope verification before production classification. D: no explicit reference; retain ownership and inspect indirect calls. E: compatibility and policy qualification; no new provider inferred. All rows open.

## Individual register

### AC-R001 — accruals.rs

Route: E. Evidence: `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-01.md`.

Path: `rust/crates/domains/accounting/src/accruals.rs`

Git blob: `7ab40d83ff61a2f4c4705271742092f341391c69`. Source lines: 33,178,288–289.

Observed: Money; named_currency; day_of/date_of.

Proposed contract and acceptance: Validate currency and dates; exact recognition/reversal; accounting owns policy.

Status: open; no Rust execution or migration.

Cutover: preserve existing Common contracts; map errors at Accounting boundary; verify relevant Rust regression and historical compatibility before release. No new Common dependency or interface authorised.

### AC-R002 — aged_payables.rs

Route: E. Evidence: `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-01.md`.

Path: `rust/crates/domains/accounting/src/aged_payables.rs`

Git blob: `3fef8e2e869429c3f90879d161bd04042d398a0d`. Source lines: 16–17,275,356.

Observed: days_between; Money; zero fallbacks.

Proposed contract and acceptance: Inspect fallback provenance; distinguish absence from invalid evidence; test due-date boundaries.

Status: open; no Rust execution or migration.

Cutover: preserve existing Common contracts; map errors at Accounting boundary; verify relevant Rust regression and historical compatibility before release. No new Common dependency or interface authorised.

### AC-R003 — aged_receivables.rs

Route: A. Evidence: `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-01.md`.

Path: `rust/crates/domains/accounting/src/aged_receivables.rs`

Git blob: `481609d9dd466a7333b7026d89965cd94612cc61`. Source lines: 24–25,229,340–341.

Observed: days_between; Money; parse errors become zero in sorting.

Proposed contract and acceptance: Validate before sorting; propagate typed failure; preserve deterministic ordering.

Status: open; no Rust execution or migration.

Cutover: preserve existing Common contracts; map errors at Accounting boundary; verify relevant Rust regression and historical compatibility before release. No new Common dependency or interface authorised.

### AC-R004 — ageing.rs

Route: E. Evidence: `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-01.md`.

Path: `rust/crates/domains/accounting/src/ageing.rs`

Git blob: `82d502fa6899e2e6645a6b677322f131e90ca148`. Source lines: 12–13.

Observed: days_between; Money.

Proposed contract and acceptance: Signed date differences, leap days, exact totals; ageing policy stays in Accounting.

Status: open; no Rust execution or migration.

Cutover: preserve existing Common contracts; map errors at Accounting boundary; verify relevant Rust regression and historical compatibility before release. No new Common dependency or interface authorised.

### AC-R005 — bad_debts.rs

Route: C. Evidence: `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-01.md`.

Path: `rust/crates/domains/accounting/src/bad_debts.rs`

Git blob: `6869405c70bf1771731079bb436f81eea6e2c6ec`. Source lines: 164.

Observed: Money import; scope not established by excerpt.

Proposed contract and acceptance: Inspect import scope before production classification; exact write-off acceptance.

Status: open; no Rust execution or migration.

Cutover: preserve existing Common contracts; map errors at Accounting boundary; verify relevant Rust regression and historical compatibility before release. No new Common dependency or interface authorised.

### AC-R006 — balance_sheet.rs

Route: E. Evidence: `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-01.md`.

Path: `rust/crates/domains/accounting/src/balance_sheet.rs`

Git blob: `5fcb0906191387b70830a61a4b7bcedce502d8b7`. Source lines: 21,41,187–188,202.

Observed: Money; zero accumulators.

Proposed contract and acceptance: Preserve exact totals; qualify undefined ratios; statement classification remains Accounting.

Status: open; no Rust execution or migration.

Cutover: preserve existing Common contracts; map errors at Accounting boundary; verify relevant Rust regression and historical compatibility before release. No new Common dependency or interface authorised.

### AC-R007 — bank_reconciliation.rs

Route: E. Evidence: `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-01.md`.

Path: `rust/crates/domains/accounting/src/bank_reconciliation.rs`

Git blob: `eb83d71b98381be1e63e58aeea4a8fe6acb7a002`. Source lines: 23,213–214,261,285.

Observed: Money; unexplained == zero.

Proposed contract and acceptance: Test one-quantum discrepancy and incomplete evidence; equality is not proof of completeness.

Status: open; no Rust execution or migration.

Cutover: preserve existing Common contracts; map errors at Accounting boundary; verify relevant Rust regression and historical compatibility before release. No new Common dependency or interface authorised.

### AC-R008 — bookkeeping.rs

Route: E. Evidence: `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-01.md`.

Path: `rust/crates/domains/accounting/src/bookkeeping.rs`

Git blob: `35ea0e2b991696f3c23ad58100208b99bb350250`. Source lines: 39,232,284,353,367,531–532,647–653.

Observed: Money; exact comparisons and accumulators.

Proposed contract and acceptance: Preserve signed balances; distinguish explicit zero fields from unknown evidence; workflows remain Accounting.

Status: open; no Rust execution or migration.

Cutover: preserve existing Common contracts; map errors at Accounting boundary; verify relevant Rust regression and historical compatibility before release. No new Common dependency or interface authorised.

### AC-R009 — cash_flow.rs

Route: B. Evidence: `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-02.md`.

Path: `rust/crates/domains/accounting/src/cash_flow.rs`

Git blob: `b5dc9f0871c5f64dc31e134ab3bf1403dcb8df5f`. Source lines: 14,22,98,151.

Observed: Money; JSON as_f64 with zero fallback.

Proposed contract and acceptance: Lossless decimal ingestion; reject invalid input; test forty-digit values and one-quantum differences.

Status: open; no Rust execution or migration.

Cutover: preserve existing Common contracts; map errors at Accounting boundary; verify relevant Rust regression and historical compatibility before release. No new Common dependency or interface authorised.

### AC-R010 — cash_flow_schedule.rs

Route: E. Evidence: `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-02.md`.

Path: `rust/crates/domains/accounting/src/cash_flow_schedule.rs`

Git blob: `a72949d9a81225838ed6cc4fc8b383d80999034c`. Source lines: 23,55–60,72.

Observed: Money; absent outflow padded with zero.

Proposed contract and acceptance: Qualify explicit padding policy; distinguish missing evidence from intentional padding; test unequal lengths.

Status: open; no Rust execution or migration.

Cutover: preserve existing Common contracts; map errors at Accounting boundary; verify relevant Rust regression and historical compatibility before release. No new Common dependency or interface authorised.

### AC-R011 — cashbook.rs

Route: E. Evidence: `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-02.md`.

Path: `rust/crates/domains/accounting/src/cashbook.rs`

Git blob: `8e98c1e6add281662bbd5816cf65f3da6ed21677`. Source lines: 27,307,427,444,848.

Observed: Money import; entry and position interfaces.

Proposed contract and acceptance: Preserve exact signed balances; verify posting and voiding through authoritative owners.

Status: open; no Rust execution or migration.

Cutover: preserve existing Common contracts; map errors at Accounting boundary; verify relevant Rust regression and historical compatibility before release. No new Common dependency or interface authorised.

### AC-R012 — chart.rs

Route: D. Evidence: `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-02.md`.

Path: `rust/crates/domains/accounting/src/chart.rs`

Git blob: `89dd720a678bd1a762a932e4afd01690a7390c31`. Source lines: 255,272,284.

Observed: No explicit Common reference in selected scan.

Proposed contract and acceptance: Keep chart policy in Accounting; no invented dependency.

Status: open; no Rust execution or migration.

Cutover: preserve existing Common contracts; map errors at Accounting boundary; verify relevant Rust regression and historical compatibility before release. No new Common dependency or interface authorised.

### AC-R013 — company_accounting.rs

Route: B. Evidence: `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-02.md`.

Path: `rust/crates/domains/accounting/src/company_accounting.rs`

Git blob: `f56f0f93defb59bef11e718227414676a5c76279`. Source lines: 35,752,805,809,821.

Observed: Money; shareholder register as_f64.

Proposed contract and acceptance: Qualify ownership quantities and ratios; exact proportional distribution; inspect fallback provenance.

Status: open; no Rust execution or migration.

Cutover: preserve existing Common contracts; map errors at Accounting boundary; verify relevant Rust regression and historical compatibility before release. No new Common dependency or interface authorised.

### AC-R014 — departments.rs

Route: B. Evidence: `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-02.md`.

Path: `rust/crates/domains/accounting/src/departments.rs`

Git blob: `2a63eb1888a7938d9a2ace7de585a711fdcc91dc`. Source lines: 39,273,377,768.

Observed: Money; percentage as_f64 with default.

Proposed contract and acceptance: Reject invalid percentages; exact weights and residual conservation; distinguish missing from zero.

Status: open; no Rust execution or migration.

Cutover: preserve existing Common contracts; map errors at Accounting boundary; verify relevant Rust regression and historical compatibility before release. No new Common dependency or interface authorised.

### AC-R015 — depreciation.rs

Route: E. Evidence: `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-02.md`.

Path: `rust/crates/domains/accounting/src/depreciation.rs`

Git blob: `8ec58c8f229b71fc9bf9186a4fcfa673663b2f91`. Source lines: 26,299,380,407.

Observed: Money import; depreciation posting interfaces.

Proposed contract and acceptance: Qualify exact arithmetic and residual conservation; recognition stays Accounting, asset lifecycle stays Assets.

Status: open; no Rust execution or migration.

Cutover: preserve existing Common contracts; map errors at Accounting boundary; verify relevant Rust regression and historical compatibility before release. No new Common dependency or interface authorised.

### AC-R016 — document_currency.rs

Route: B. Evidence: `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-02.md`.

Path: `rust/crates/domains/accounting/src/document_currency.rs`

Git blob: `4a0b0007dbbc04595fa753aba4e47c830df93bc1`. Source lines: 13,49,63,74.

Observed: Money; named_currency; exchange_rate; literal one parse fallback.

Proposed contract and acceptance: Validate currency and positive rates; exact identity rate; preserve explicit conversion errors.

Status: open; no Rust execution or migration.

Cutover: preserve existing Common contracts; map errors at Accounting boundary; verify relevant Rust regression and historical compatibility before release. No new Common dependency or interface authorised.

### AC-R017 — doubtful_debts.rs

Route: E. Evidence: `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-03.md`.

Path: `rust/crates/domains/accounting/src/doubtful_debts.rs`

Git blob: `61092bbbf86621edebf48b774bf6c572edd73ea6`. Source lines: 40,81,181.

Observed: Money import; provision interfaces.

Proposed contract and acceptance: Exact signed impairment arithmetic; recognition remains Accounting.

Status: open; no Rust execution or migration.

Cutover: preserve existing Common contracts; map errors at Accounting boundary; verify relevant Rust regression and historical compatibility before release. No new Common dependency or interface authorised.

### AC-R018 — exchange.rs

Route: E. Evidence: `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-03.md`.

Path: `rust/crates/domains/accounting/src/exchange.rs`

Git blob: `e42bd492c01c6bf26602139aa5dbd83784e7f7ba`. Source lines: 13,33,51.

Observed: Money; rate-side and exchange differences interfaces.

Proposed contract and acceptance: Preserve rate orientation; reject invalid rates; policy stays Accounting.

Status: open; no Rust execution or migration.

Cutover: preserve existing Common contracts; map errors at Accounting boundary; verify relevant Rust regression and historical compatibility before release. No new Common dependency or interface authorised.

### AC-R019 — expenses.rs

Route: C. Evidence: `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-03.md`.

Path: `rust/crates/domains/accounting/src/expenses.rs`

Git blob: `d46245b83ebf2a4e02fbe2fba8c5577abea58852`. Source lines: 109,128,346,391.

Observed: Money reference at 391; scope not established.

Proposed contract and acceptance: Verify production versus test scope; exact expense amounts.

Status: open; no Rust execution or migration.

Cutover: preserve existing Common contracts; map errors at Accounting boundary; verify relevant Rust regression and historical compatibility before release. No new Common dependency or interface authorised.

### AC-R020 — facts.rs

Route: D. Evidence: `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-03.md`.

Path: `rust/crates/domains/accounting/src/facts.rs`

Git blob: `a695b39eb030e78d169dd4c7f938b6527d2e79a0`. Source lines: 303.

Observed: No explicit Common reference in selected scan.

Proposed contract and acceptance: Do not infer direct dependency; verify financial evidence through authoritative interfaces.

Status: open; no Rust execution or migration.

Cutover: preserve existing Common contracts; map errors at Accounting boundary; verify relevant Rust regression and historical compatibility before release. No new Common dependency or interface authorised.

### AC-R021 — find.rs

Route: C. Evidence: `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-03.md`.

Path: `rust/crates/domains/accounting/src/find.rs`

Git blob: `de1be055ecc52582b15f1f61e20f5b059b2568fe`. Source lines: 41,146.

Observed: Money::parse(figure).expect; scope not established.

Proposed contract and acceptance: Verify test versus production scope; preserve exact search values; no panic on untrusted input.

Status: open; no Rust execution or migration.

Cutover: preserve existing Common contracts; map errors at Accounting boundary; verify relevant Rust regression and historical compatibility before release. No new Common dependency or interface authorised.

### AC-R022 — fund_accounting.rs

Route: E. Evidence: `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-03.md`.

Path: `rust/crates/domains/accounting/src/fund_accounting.rs`

Git blob: `afdd0ac5ca8f77311c256ca206e3696d047d07b0`. Source lines: 20,27,32,106.

Observed: Money; net_assets and totals.

Proposed contract and acceptance: Conserve signed fund balances; restrictions remain Accounting.

Status: open; no Rust execution or migration.

Cutover: preserve existing Common contracts; map errors at Accounting boundary; verify relevant Rust regression and historical compatibility before release. No new Common dependency or interface authorised.

### AC-R023 — fx_balances.rs

Route: A. Evidence: `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-03.md`.

Path: `rust/crates/domains/accounting/src/fx_balances.rs`

Git blob: `f9ec91124a9f9b964202d11c5eba707de0c0cf45`. Source lines: 18,69,111,328,331.

Observed: Money; error-to-zero fallbacks for outstanding_units and outstanding_carried.

Proposed contract and acceptance: Reject malformed amounts or mark incomplete; distinguish absence from zero; test one-quantum and forty-digit values.

Status: open; no Rust execution or migration.

Cutover: preserve existing Common contracts; map errors at Accounting boundary; verify relevant Rust regression and historical compatibility before release. No new Common dependency or interface authorised.

### AC-R024 — fx_revaluation.rs

Route: E. Evidence: `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-03.md`.

Path: `rust/crates/domains/accounting/src/fx_revaluation.rs`

Git blob: `52a5324e518c0c23271a96daf960485a351a7658`. Source lines: 15,42,68,90.

Observed: Money; fx::difference(carried, restated).

Proposed contract and acceptance: Preserve sign orientation and exact difference; recognition stays Accounting.

Status: open; no Rust execution or migration.

Cutover: preserve existing Common contracts; map errors at Accounting boundary; verify relevant Rust regression and historical compatibility before release. No new Common dependency or interface authorised.

### AC-R025 — fx_settlement.rs

Route: B. Evidence: `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-04.md`.

Path: `rust/crates/domains/accounting/src/fx_settlement.rs`

Git blob: `c68fd16c731f9fb9084ce776e5283556419a0714`. Source lines: 13,72,365.

Observed: Money; fx::difference; empty share fallback.

Proposed contract and acceptance: Preserve sign orientation and exact allocation; qualify empty share before mutation.

Status: open; no Rust execution or migration.

Cutover: preserve existing Common contracts; map errors at Accounting boundary; verify relevant Rust regression and historical compatibility before release. No new Common dependency or interface authorised.

### AC-R026 — ifrs_reports.rs

Route: D. Evidence: `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-04.md`.

Path: `rust/crates/domains/accounting/src/ifrs_reports.rs`

Git blob: `8d871d6b026b1c41d8b7bef19c02a15997f175ee`. Source lines: 36,102,161.

Observed: No explicit Common reference in selected scan.

Proposed contract and acceptance: Keep report approval and notes in Accounting; qualify indirect dependencies.

Status: open; no Rust execution or migration.

Cutover: preserve existing Common contracts; map errors at Accounting boundary; verify relevant Rust regression and historical compatibility before release. No new Common dependency or interface authorised.

### AC-R027 — intercompany.rs

Route: D. Evidence: `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-04.md`.

Path: `rust/crates/domains/accounting/src/intercompany.rs`

Git blob: `e5a940b09b6e7def22565f1cef7a34a643f8a1a7`. Source lines: 61,118,165.

Observed: No explicit Common reference in selected scan.

Proposed contract and acceptance: Keep matching and eliminations in Accounting; test exact matched amounts.

Status: open; no Rust execution or migration.

Cutover: preserve existing Common contracts; map errors at Accounting boundary; verify relevant Rust regression and historical compatibility before release. No new Common dependency or interface authorised.

### AC-R028 — ledger_book.rs

Route: E. Evidence: `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-04.md`.

Path: `rust/crates/domains/accounting/src/ledger_book.rs`

Git blob: `39d21eade66c26826f81fd86b96bd7571226064a`. Source lines: 46,400,663,952,1117,1257,1506,1566,1612,1721.

Observed: Money; posting and reporting interfaces.

Proposed contract and acceptance: Preserve exact balances and reporting as of committed evidence; Ledger Core retains invariants.

Status: open; no Rust execution or migration.

Cutover: preserve existing Common contracts; map errors at Accounting boundary; verify relevant Rust regression and historical compatibility before release. No new Common dependency or interface authorised.

### AC-R029 — measures.rs

Route: A. Evidence: `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-04.md`.

Path: `rust/crates/domains/accounting/src/measures.rs`

Git blob: `dc3b7145293f51943be5b280100db4183e46ec63`. Source lines: 28,136,144,344,350.

Observed: Money; day_of; parse errors converted to zero.

Proposed contract and acceptance: Reject malformed measure inputs or mark incomplete; test genuine zero separately.

Status: open; no Rust execution or migration.

Cutover: preserve existing Common contracts; map errors at Accounting boundary; verify relevant Rust regression and historical compatibility before release. No new Common dependency or interface authorised.

### AC-R030 — opening_balances.rs

Route: E. Evidence: `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-04.md`.

Path: `rust/crates/domains/accounting/src/opening_balances.rs`

Git blob: `14bc686177f32611d599052182b4cf9d92708632`. Source lines: 26,252,253.

Observed: Money; day_of and date_of.

Proposed contract and acceptance: Validate civil date roundtrip and exact opening amounts.

Status: open; no Rust execution or migration.

Cutover: preserve existing Common contracts; map errors at Accounting boundary; verify relevant Rust regression and historical compatibility before release. No new Common dependency or interface authorised.

### AC-R031 — payroll.rs

Route: E. Evidence: `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-04.md`.

Path: `rust/crates/domains/accounting/src/payroll.rs`

Git blob: `077e60047c87a447f5d664bfcf186f88b59ad704`. Source lines: 33,219,351.

Observed: Money; payroll posting interfaces.

Proposed contract and acceptance: Preserve exact signed payroll amounts; payroll policy remains domain-owned.

Status: open; no Rust execution or migration.

Cutover: preserve existing Common contracts; map errors at Accounting boundary; verify relevant Rust regression and historical compatibility before release. No new Common dependency or interface authorised.

### AC-R032 — periods.rs

Route: E. Evidence: `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-04.md`.

Path: `rust/crates/domains/accounting/src/periods.rs`

Git blob: `61b139fd466daac47ae3f3a6169bc26082529a26`. Source lines: 22,85,164,217,231.

Observed: Public re-export dates::month_of.

Proposed contract and acceptance: Preserve public signature and invalid-date semantics; closing policy remains Accounting.

Status: open; no Rust execution or migration.

Cutover: preserve existing Common contracts; map errors at Accounting boundary; verify relevant Rust regression and historical compatibility before release. No new Common dependency or interface authorised.

### AC-R033 — progress.rs

Route: A. Evidence: `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-05.md`.

Path: `rust/crates/domains/accounting/src/progress.rs`

Git blob: `2897593088cd6ecdf41b3c31551d45945e927a63`. Source lines: 25,167,185,246,251,256.

Observed: Money; five parse-error zero substitutions.

Consumer-side acceptance: Propagate existing parse errors or explicitly mark incomplete; test malformed, absent and genuine zero separately.

Status: open; no implementation or Rust execution.

Cutover: preserve existing Common contracts; map errors at Accounting boundary; verify relevant Rust regression and historical compatibility before release. No new Common dependency or interface authorised.

### AC-R034 — revenue_recognition.rs

Route: B. Evidence: `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-05.md`.

Path: `rust/crates/domains/accounting/src/revenue_recognition.rs`

Git blob: `a32435b6e21d9f6351c3a9052b122ceaac45dd79`. Source lines: 32,93,109,360.

Observed: Money; allocation and recognition declarations.

Consumer-side acceptance: Qualify existing allocation contract before use; test signed conservation, residual and empty obligations; recognition remains Accounting.

Status: open; no implementation or Rust execution.

Cutover: preserve existing Common contracts; map errors at Accounting boundary; verify relevant Rust regression and historical compatibility before release. No new Common dependency or interface authorised.

### AC-R035 — standards.rs

Route: B. Evidence: `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-05.md`.

Path: `rust/crates/domains/accounting/src/standards.rs`

Git blob: `e9d3c383d375815a9db61c4bd7807cfec0b557d6`. Source lines: 127,148,155,326,453,478,557.

Observed: No explicit Common reference; catalogue and policy declarations.

Consumer-side acceptance: Map reference identifiers and editions to established Common standards design; retain organisation policies; no duplicate foundational registry.

Status: open; no implementation or Rust execution.

Cutover: preserve existing Common contracts; map errors at Accounting boundary; verify relevant Rust regression and historical compatibility before release. No new Common dependency or interface authorised.

### AC-R036 — stock_adjustments.rs

Route: C. Evidence: `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-05.md`.

Path: `rust/crates/domains/accounting/src/stock_adjustments.rs`

Git blob: `fa4a512e67644b91d6e5783b4fa53255cbba3dcf`. Source lines: 85,173,201,205.

Observed: Money reference after cfg(test).

Consumer-side acceptance: Classify as test-scope lexical evidence; verify exact stock adjustment valuation and indirect production dependencies.

Status: open; no implementation or Rust execution.

Cutover: preserve existing Common contracts; map errors at Accounting boundary; verify relevant Rust regression and historical compatibility before release. No new Common dependency or interface authorised.

### AC-R037 — subsidiary_journals.rs

Route: A. Evidence: `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-05.md`.

Path: `rust/crates/domains/accounting/src/subsidiary_journals.rs`

Git blob: `2ec9182d9e74ad57acaba8532a9bb11b6a430ba0`. Source lines: 41,1452,1467,1540.

Observed: Money; days_between unwrap_or(0).

Consumer-side acceptance: Handle existing optional date result in Accounting; reject invalid date or mark incomplete, distinguish same-day zero.

Status: open; no implementation or Rust execution.

Cutover: preserve existing Common contracts; map errors at Accounting boundary; verify relevant Rust regression and historical compatibility before release. No new Common dependency or interface authorised.

### AC-R038 — suspense.rs

Route: E. Evidence: `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-05.md`.

Path: `rust/crates/domains/accounting/src/suspense.rs`

Git blob: `ef766f769d4ace2c3a6f911a79f99992d46dc68f`. Source lines: 16,117,219,305.

Observed: Money; suspense interfaces.

Consumer-side acceptance: Test exact signed discrepancy and clearing; retain financial interpretation in Accounting.

Status: open; no implementation or Rust execution.

Cutover: preserve existing Common contracts; map errors at Accounting boundary; verify relevant Rust regression and historical compatibility before release. No new Common dependency or interface authorised.

### AC-R039 — tax.rs

Route: E. Evidence: `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-05.md`.

Path: `rust/crates/domains/accounting/src/tax.rs`

Git blob: `62479f069a132fc60c5c02c1f303a3ba22b73c78`. Source lines: 12,53,116,117.

Observed: Money; absent debit/credit map defaults.

Consumer-side acceptance: Qualify completeness before accepting absent map entries as zero; test genuine empty aggregate and malformed evidence separately.

Status: open; no implementation or Rust execution.

Cutover: preserve existing Common contracts; map errors at Accounting boundary; verify relevant Rust regression and historical compatibility before release. No new Common dependency or interface authorised.

### AC-R040 — tax_ledger.rs

Route: E. Evidence: `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-05.md`.

Path: `rust/crates/domains/accounting/src/tax_ledger.rs`

Git blob: `6dd7bab7151b1687656b7060d1582df4a88effe6`. Source lines: 21,124,321.

Observed: Money; tax ledger and settlement interfaces.

Consumer-side acceptance: Test exact signed settlement and residual; preserve domain and Ledger Core authority.

Status: open; no implementation or Rust execution.

Cutover: preserve existing Common contracts; map errors at Accounting boundary; verify relevant Rust regression and historical compatibility before release. No new Common dependency or interface authorised.

### AC-R041 — taxes.rs

Route: B. Evidence: `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-06.md`.

Path: `rust/crates/domains/accounting/src/taxes.rs`

Git blob: `d3f16760b78d8f5818cd7df7d0d7e31c1afd9f1d`. Source lines: 20,139,262,300,478,525,676,939.

Observed: Money; tax configuration and computation declarations. Import precedes test declaration.

Consumer acceptance: Use existing exact Money, qualified rate and rounding contracts; statutory rules stay with taxation/regulatory authorities. Test invalid rates, signed adjustments, rounding residual and edition applicability.

Status: open; no Rust execution.

Cutover: preserve existing Common contracts; map errors at Accounting boundary; verify relevant Rust regression and historical compatibility before release. No new Common dependency or interface authorised.

### AC-R042 — trading_account.rs

Route: E. Evidence: `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-06.md`.

Path: `rust/crates/domains/accounting/src/trading_account.rs`

Git blob: `06721c1c7279e54b3affa0a2e18608cbfcef2a8e`. Source lines: 15,77,126,151,160.

Observed: Money; generate/list/get declarations. Import precedes test declaration.

Consumer acceptance: Test exact signed revenue and cost totals, forty-digit values and gross profit; incomplete evidence must not become zero. Accounting owns statement classification.

Status: open; no Rust execution.

Cutover: preserve existing Common contracts; map errors at Accounting boundary; verify relevant Rust regression and historical compatibility before release. No new Common dependency or interface authorised.

### AC-R043 — year_end_close.rs

Route: E. Evidence: `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-06.md`.

Path: `rust/crates/domains/accounting/src/year_end_close.rs`

Git blob: `647de253e1163580812aed6d39754cbb8cb97703`. Source lines: 30,69,242,272.

Observed: Money; close_year and list_closed_years declarations. Import precedes test declaration.

Consumer acceptance: Test balanced closing entries, duplicate retry, failed commit recovery, historical immutability and reporting without closing. Accounting owns orchestration; Ledger Core owns posting invariants.

Status: open; no Rust execution.

Cutover: preserve existing Common contracts; map errors at Accounting boundary; verify relevant Rust regression and historical compatibility before release. No new Common dependency or interface authorised.

## Sequencing

1. Verify actual signatures and scope, then correct A error propagation without changing Common. 2. Resolve B against existing provider contracts and wire editions; unavailable implementations block cutover. 3. Resolve C and D with source and compiler evidence. 4. Qualify E policy and compatibility. 5. Run independent financial integrity, replay, concurrency and reporting tests.

## Continuous reporting and recovery

Use consistent committed snapshots and explicit effective/reporting time. Do not require period close for current reports. Preserve original entries, reversal links, idempotency and Ledger Core posting authority. Failed or incomplete evidence cannot be reported as complete. Verify offline replay and retry without duplicate durable effects.

## Admission

Require pinned source, Cargo feature/target evidence, Rust test command and results, historical compatibility fixtures and independent review. No readiness gate closed. Any foundational gap requires separate approval.