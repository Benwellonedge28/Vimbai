# Accounting-to-Common authoritative contract binding — Batch 210

Pinned commit: `20489782b237c1f0b01303cb5a7a3be3f03eb7d7`. Frozen architecture; no new provider contracts or dependency edges. Existing source declarations are not executable assurance.

## Fresh provider evidence

- FC-156 `src/lib.rs` blob `73ad8040a697df04af553b24bb660f5b624d1a4a`: Money and MoneyError re-export; 12 public modules.

- FC-153 `src/money.rs` blob `b16044469561c837cd6dde8ab67bf3f6600dca05`: parse -> Result<Self, MoneyError>; from_json -> Result<Self,String>; plus/minus/times/over -> Self; allocate -> Vec<Money>; percentage/ratio_pct -> Self.

- FC-147 `src/dates.rs` blob `c6a2e8b74659c24ef1981631cfe21b09d854d615`: day_of/days_between -> Option<i64>; month_of -> Option<String>; date_of -> String.

- FC-148 `src/document_money.rs` blob `fabb46fc940676e3b61a220314d82361ecbcc5a0`: named_currency -> String; exchange_rate -> Result<Option<Money>,String>.

- FC-149 `src/fx.rs` blob `dfbb3fe43bbfae3bdbb6e67eb42d1edc1b658b18`: difference -> Money.

## Individual bindings

Existing interface references below inherit the selected lexical evidence from Batch 209. Candidate FCs are semantic design targets only; they do not imply public export or implementation. All records remain open.

### AC-R001 — accruals.rs

Observed: Money; named_currency; day_of/date_of.

Existing provider declarations: FC-153 `src/money.rs`; FC-156 `src/lib.rs`; FC-147 `src/dates.rs`; FC-148 `src/document_money.rs`

Existing design targets: FC-024 `src/monetary/representation/amount.rs`; FC-025 `src/monetary/representation/currency_amount.rs`; FC-040 `src/monetary/validation/currency_compatibility.rs`; FC-075 `src/temporal/civil_date.rs`; FC-080 `src/temporal/parsing.rs`

Route E. Preserve current interface and qualify policy and compatibility.

Acceptance inherited from Batch 209: Proposed contract and acceptance: Validate currency and dates; exact recognition/reversal; accounting owns policy.

### AC-R002 — aged_payables.rs

Observed: days_between; Money; zero fallbacks.

Existing provider declarations: FC-153 `src/money.rs`; FC-156 `src/lib.rs`; FC-147 `src/dates.rs`

Existing design targets: FC-024 `src/monetary/representation/amount.rs`; FC-075 `src/temporal/civil_date.rs`; FC-077 `src/temporal/duration.rs`; FC-069 `src/accumulation/sum.rs`

Route E. Preserve current interface and qualify policy and compatibility.

Acceptance inherited from Batch 209: Proposed contract and acceptance: Inspect fallback provenance; distinguish absence from invalid evidence; test due-date boundaries.

### AC-R003 — aged_receivables.rs

Observed: days_between; Money; parse errors become zero in sorting.

Existing provider declarations: FC-153 `src/money.rs`; FC-156 `src/lib.rs`; FC-147 `src/dates.rs`

Existing design targets: FC-024 `src/monetary/representation/amount.rs`; FC-002 `src/numeric/decimal/parsing.rs`; FC-029 `src/monetary/arithmetic/comparison.rs`; FC-075 `src/temporal/civil_date.rs`; FC-077 `src/temporal/duration.rs`

Route A. Correct consumer Result/Option handling after verifying caller error mapping.

Acceptance inherited from Batch 209: Proposed contract and acceptance: Validate before sorting; propagate typed failure; preserve deterministic ordering.

### AC-R004 — ageing.rs

Observed: days_between; Money.

Existing provider declarations: FC-153 `src/money.rs`; FC-156 `src/lib.rs`; FC-147 `src/dates.rs`

Existing design targets: FC-024 `src/monetary/representation/amount.rs`; FC-075 `src/temporal/civil_date.rs`; FC-077 `src/temporal/duration.rs`

Route E. Preserve current interface and qualify policy and compatibility.

Acceptance inherited from Batch 209: Proposed contract and acceptance: Signed date differences, leap days, exact totals; ageing policy stays in Accounting.

### AC-R005 — bad_debts.rs

Observed: Money import; scope not established by excerpt.

Existing provider declarations: FC-153 `src/money.rs`; FC-156 `src/lib.rs`

Existing design targets: FC-024 `src/monetary/representation/amount.rs`; FC-039 `src/monetary/validation/amount.rs`

Route C. Verify import scope; no production dependency inferred.

Acceptance inherited from Batch 209: Proposed contract and acceptance: Inspect import scope before production classification; exact write-off acceptance.

### AC-R006 — balance_sheet.rs

Observed: Money; zero accumulators.

Existing provider declarations: FC-153 `src/money.rs`; FC-156 `src/lib.rs`

Existing design targets: FC-024 `src/monetary/representation/amount.rs`; FC-069 `src/accumulation/sum.rs`; FC-031 `src/monetary/arithmetic/division.rs`

Route E. Preserve current interface and qualify policy and compatibility.

Acceptance inherited from Batch 209: Proposed contract and acceptance: Preserve exact totals; qualify undefined ratios; statement classification remains Accounting.

### AC-R007 — bank_reconciliation.rs

Observed: Money; unexplained == zero.

Existing provider declarations: FC-153 `src/money.rs`; FC-156 `src/lib.rs`

Existing design targets: FC-024 `src/monetary/representation/amount.rs`; FC-028 `src/monetary/arithmetic/subtraction.rs`; FC-029 `src/monetary/arithmetic/comparison.rs`; FC-069 `src/accumulation/sum.rs`

Route E. Preserve current interface and qualify policy and compatibility.

Acceptance inherited from Batch 209: Proposed contract and acceptance: Test one-quantum discrepancy and incomplete evidence; equality is not proof of completeness.

### AC-R008 — bookkeeping.rs

Observed: Money; exact comparisons and accumulators.

Existing provider declarations: FC-153 `src/money.rs`; FC-156 `src/lib.rs`

Existing design targets: FC-024 `src/monetary/representation/amount.rs`; FC-027 `src/monetary/arithmetic/addition.rs`; FC-028 `src/monetary/arithmetic/subtraction.rs`; FC-069 `src/accumulation/sum.rs`

Route E. Preserve current interface and qualify policy and compatibility.

Acceptance inherited from Batch 209: Proposed contract and acceptance: Preserve signed balances; distinguish explicit zero fields from unknown evidence; workflows remain Accounting.

### AC-R009 — cash_flow.rs

Observed: Money; JSON as_f64 with zero fallback.

Existing provider declarations: FC-153 `src/money.rs`; FC-156 `src/lib.rs`

Existing design targets: FC-024 `src/monetary/representation/amount.rs`; FC-002 `src/numeric/decimal/parsing.rs`; FC-032 `src/monetary/conversion/exact.rs`; FC-033 `src/monetary/conversion/loss_detection.rs`; FC-092 `src/encoding/canonical/decimal.rs`; FC-096 `src/encoding/structured/extraction.rs`; FC-097 `src/encoding/structured/presence.rs`

Route B. Block strict migration until existing designed provider and wire contracts are qualified.

Acceptance inherited from Batch 209: Proposed contract and acceptance: Lossless decimal ingestion; reject invalid input; test forty-digit values and one-quantum differences.

### AC-R010 — cash_flow_schedule.rs

Observed: Money; absent outflow padded with zero.

Existing provider declarations: FC-153 `src/money.rs`; FC-156 `src/lib.rs`

Existing design targets: FC-024 `src/monetary/representation/amount.rs`; FC-067 `src/primitives/values/presence.rs`; FC-069 `src/accumulation/sum.rs`; FC-074 `src/accumulation/signed_movement.rs`

Route E. Preserve current interface and qualify policy and compatibility.

Acceptance inherited from Batch 209: Proposed contract and acceptance: Qualify explicit padding policy; distinguish missing evidence from intentional padding; test unequal lengths.

### AC-R011 — cashbook.rs

Observed: Money import; entry and position interfaces.

Existing provider declarations: FC-153 `src/money.rs`; FC-156 `src/lib.rs`

Existing design targets: FC-024 `src/monetary/representation/amount.rs`; FC-027 `src/monetary/arithmetic/addition.rs`; FC-028 `src/monetary/arithmetic/subtraction.rs`; FC-069 `src/accumulation/sum.rs`

Route E. Preserve current interface and qualify policy and compatibility.

Acceptance inherited from Batch 209: Proposed contract and acceptance: Preserve exact signed balances; verify posting and voiding through authoritative owners.

### AC-R012 — chart.rs

Observed: No explicit Common reference in selected scan.

Existing provider declarations: None directly established; do not infer dependency.

Existing design targets: No direct binding admitted; inspect indirect calls and ownership.

Route D. Inspect indirect calls; no direct dependency inferred.

Acceptance inherited from Batch 209: Proposed contract and acceptance: Keep chart policy in Accounting; no invented dependency.

### AC-R013 — company_accounting.rs

Observed: Money; shareholder register as_f64.

Existing provider declarations: FC-153 `src/money.rs`; FC-156 `src/lib.rs`

Existing design targets: FC-024 `src/monetary/representation/amount.rs`; FC-008 `src/numeric/fractions/rational.rs`; FC-009 `src/numeric/fractions/ratio.rs`; FC-010 `src/numeric/fractions/percentage.rs`; FC-035 `src/monetary/allocation/proportional.rs`; FC-038 `src/monetary/allocation/reconciliation.rs`

Route B. Block strict migration until existing designed provider and wire contracts are qualified.

Acceptance inherited from Batch 209: Proposed contract and acceptance: Qualify ownership quantities and ratios; exact proportional distribution; inspect fallback provenance.

### AC-R014 — departments.rs

Observed: Money; percentage as_f64 with default.

Existing provider declarations: FC-153 `src/money.rs`; FC-156 `src/lib.rs`

Existing design targets: FC-024 `src/monetary/representation/amount.rs`; FC-010 `src/numeric/fractions/percentage.rs`; FC-035 `src/monetary/allocation/proportional.rs`; FC-037 `src/monetary/allocation/remainder.rs`; FC-038 `src/monetary/allocation/reconciliation.rs`

Route B. Block strict migration until existing designed provider and wire contracts are qualified.

Acceptance inherited from Batch 209: Proposed contract and acceptance: Reject invalid percentages; exact weights and residual conservation; distinguish missing from zero.

### AC-R015 — depreciation.rs

Observed: Money import; depreciation posting interfaces.

Existing provider declarations: FC-153 `src/money.rs`; FC-156 `src/lib.rs`

Existing design targets: FC-024 `src/monetary/representation/amount.rs`; FC-030 `src/monetary/arithmetic/multiplication.rs`; FC-034 `src/monetary/conversion/quantized.rs`; FC-017 `src/numeric/rounding/residual.rs`

Route E. Preserve current interface and qualify policy and compatibility.

Acceptance inherited from Batch 209: Proposed contract and acceptance: Qualify exact arithmetic and residual conservation; recognition stays Accounting, asset lifecycle stays Assets.

### AC-R016 — document_currency.rs

Observed: Money; named_currency; exchange_rate; literal one parse fallback.

Existing provider declarations: FC-153 `src/money.rs`; FC-156 `src/lib.rs`; FC-148 `src/document_money.rs`

Existing design targets: FC-024 `src/monetary/representation/amount.rs`; FC-025 `src/monetary/representation/currency_amount.rs`; FC-040 `src/monetary/validation/currency_compatibility.rs`; FC-030 `src/monetary/arithmetic/multiplication.rs`; FC-034 `src/monetary/conversion/quantized.rs`

Route B. Block strict migration until existing designed provider and wire contracts are qualified.

Acceptance inherited from Batch 209: Proposed contract and acceptance: Validate currency and positive rates; exact identity rate; preserve explicit conversion errors.

### AC-R017 — doubtful_debts.rs

Observed: Money import; provision interfaces.

Existing provider declarations: FC-153 `src/money.rs`; FC-156 `src/lib.rs`

Existing design targets: FC-024 `src/monetary/representation/amount.rs`; FC-010 `src/numeric/fractions/percentage.rs`; FC-030 `src/monetary/arithmetic/multiplication.rs`; FC-034 `src/monetary/conversion/quantized.rs`

Route E. Preserve current interface and qualify policy and compatibility.

Acceptance inherited from Batch 209: Proposed contract and acceptance: Exact signed impairment arithmetic; recognition remains Accounting.

### AC-R018 — exchange.rs

Observed: Money; rate-side and exchange differences interfaces.

Existing provider declarations: FC-153 `src/money.rs`; FC-156 `src/lib.rs`

Existing design targets: FC-024 `src/monetary/representation/amount.rs`; FC-028 `src/monetary/arithmetic/subtraction.rs`; FC-025 `src/monetary/representation/currency_amount.rs`; FC-040 `src/monetary/validation/currency_compatibility.rs`

Route E. Preserve current interface and qualify policy and compatibility.

Acceptance inherited from Batch 209: Proposed contract and acceptance: Preserve rate orientation; reject invalid rates; policy stays Accounting.

### AC-R019 — expenses.rs

Observed: Money reference at 391; scope not established.

Existing provider declarations: FC-153 `src/money.rs`; FC-156 `src/lib.rs`

Existing design targets: FC-024 `src/monetary/representation/amount.rs`; FC-039 `src/monetary/validation/amount.rs`

Route C. Verify import scope; no production dependency inferred.

Acceptance inherited from Batch 209: Proposed contract and acceptance: Verify production versus test scope; exact expense amounts.

### AC-R020 — facts.rs

Observed: No explicit Common reference in selected scan.

Existing provider declarations: None directly established; do not infer dependency.

Existing design targets: No direct binding admitted; inspect indirect calls and ownership.

Route D. Inspect indirect calls; no direct dependency inferred.

Acceptance inherited from Batch 209: Proposed contract and acceptance: Do not infer direct dependency; verify financial evidence through authoritative interfaces.

### AC-R021 — find.rs

Observed: Money::parse(figure).expect; scope not established.

Existing provider declarations: FC-153 `src/money.rs`; FC-156 `src/lib.rs`

Existing design targets: FC-024 `src/monetary/representation/amount.rs`; FC-002 `src/numeric/decimal/parsing.rs`; FC-029 `src/monetary/arithmetic/comparison.rs`

Route C. Verify import scope; no production dependency inferred.

Acceptance inherited from Batch 209: Proposed contract and acceptance: Verify test versus production scope; preserve exact search values; no panic on untrusted input.

### AC-R022 — fund_accounting.rs

Observed: Money; net_assets and totals.

Existing provider declarations: FC-153 `src/money.rs`; FC-156 `src/lib.rs`

Existing design targets: FC-024 `src/monetary/representation/amount.rs`; FC-027 `src/monetary/arithmetic/addition.rs`; FC-028 `src/monetary/arithmetic/subtraction.rs`; FC-069 `src/accumulation/sum.rs`

Route E. Preserve current interface and qualify policy and compatibility.

Acceptance inherited from Batch 209: Proposed contract and acceptance: Conserve signed fund balances; restrictions remain Accounting.

### AC-R023 — fx_balances.rs

Observed: Money; error-to-zero fallbacks for outstanding_units and outstanding_carried.

Existing provider declarations: FC-153 `src/money.rs`; FC-156 `src/lib.rs`

Existing design targets: FC-024 `src/monetary/representation/amount.rs`; FC-002 `src/numeric/decimal/parsing.rs`; FC-067 `src/primitives/values/presence.rs`; FC-069 `src/accumulation/sum.rs`; FC-040 `src/monetary/validation/currency_compatibility.rs`

Route A. Correct consumer Result/Option handling after verifying caller error mapping.

Acceptance inherited from Batch 209: Proposed contract and acceptance: Reject malformed amounts or mark incomplete; distinguish absence from zero; test one-quantum and forty-digit values.

### AC-R024 — fx_revaluation.rs

Observed: Money; fx::difference(carried, restated).

Existing provider declarations: FC-153 `src/money.rs`; FC-156 `src/lib.rs`; FC-149 `src/fx.rs`

Existing design targets: FC-024 `src/monetary/representation/amount.rs`; FC-028 `src/monetary/arithmetic/subtraction.rs`; FC-030 `src/monetary/arithmetic/multiplication.rs`; FC-034 `src/monetary/conversion/quantized.rs`

Route E. Preserve current interface and qualify policy and compatibility.

Acceptance inherited from Batch 209: Proposed contract and acceptance: Preserve sign orientation and exact difference; recognition stays Accounting.

### AC-R025 — fx_settlement.rs

Observed: Money; fx::difference; empty share fallback.

Existing provider declarations: FC-153 `src/money.rs`; FC-156 `src/lib.rs`; FC-149 `src/fx.rs`

Existing design targets: FC-024 `src/monetary/representation/amount.rs`; FC-028 `src/monetary/arithmetic/subtraction.rs`; FC-035 `src/monetary/allocation/proportional.rs`; FC-037 `src/monetary/allocation/remainder.rs`; FC-038 `src/monetary/allocation/reconciliation.rs`

Route B. Block strict migration until existing designed provider and wire contracts are qualified.

Acceptance inherited from Batch 209: Proposed contract and acceptance: Preserve sign orientation and exact allocation; qualify empty share before mutation.

### AC-R026 — ifrs_reports.rs

Observed: No explicit Common reference in selected scan.

Existing provider declarations: None directly established; do not infer dependency.

Existing design targets: No direct binding admitted; inspect indirect calls and ownership.

Route D. Inspect indirect calls; no direct dependency inferred.

Acceptance inherited from Batch 209: Proposed contract and acceptance: Keep report approval and notes in Accounting; qualify indirect dependencies.

### AC-R027 — intercompany.rs

Observed: No explicit Common reference in selected scan.

Existing provider declarations: None directly established; do not infer dependency.

Existing design targets: No direct binding admitted; inspect indirect calls and ownership.

Route D. Inspect indirect calls; no direct dependency inferred.

Acceptance inherited from Batch 209: Proposed contract and acceptance: Keep matching and eliminations in Accounting; test exact matched amounts.

### AC-R028 — ledger_book.rs

Observed: Money; posting and reporting interfaces.

Existing provider declarations: FC-153 `src/money.rs`; FC-156 `src/lib.rs`

Existing design targets: FC-024 `src/monetary/representation/amount.rs`; FC-027 `src/monetary/arithmetic/addition.rs`; FC-028 `src/monetary/arithmetic/subtraction.rs`; FC-029 `src/monetary/arithmetic/comparison.rs`; FC-069 `src/accumulation/sum.rs`

Route E. Preserve current interface and qualify policy and compatibility.

Acceptance inherited from Batch 209: Proposed contract and acceptance: Preserve exact balances and reporting as of committed evidence; Ledger Core retains invariants.

### AC-R029 — measures.rs

Observed: Money; day_of; parse errors converted to zero.

Existing provider declarations: FC-153 `src/money.rs`; FC-156 `src/lib.rs`; FC-147 `src/dates.rs`

Existing design targets: FC-024 `src/monetary/representation/amount.rs`; FC-002 `src/numeric/decimal/parsing.rs`; FC-075 `src/temporal/civil_date.rs`; FC-080 `src/temporal/parsing.rs`; FC-031 `src/monetary/arithmetic/division.rs`

Route A. Correct consumer Result/Option handling after verifying caller error mapping.

Acceptance inherited from Batch 209: Proposed contract and acceptance: Reject malformed measure inputs or mark incomplete; test genuine zero separately.

### AC-R030 — opening_balances.rs

Observed: Money; day_of and date_of.

Existing provider declarations: FC-153 `src/money.rs`; FC-156 `src/lib.rs`; FC-147 `src/dates.rs`

Existing design targets: FC-024 `src/monetary/representation/amount.rs`; FC-075 `src/temporal/civil_date.rs`; FC-080 `src/temporal/parsing.rs`; FC-039 `src/monetary/validation/amount.rs`

Route E. Preserve current interface and qualify policy and compatibility.

Acceptance inherited from Batch 209: Proposed contract and acceptance: Validate civil date roundtrip and exact opening amounts.

### AC-R031 — payroll.rs

Observed: Money; payroll posting interfaces.

Existing provider declarations: FC-153 `src/money.rs`; FC-156 `src/lib.rs`

Existing design targets: FC-024 `src/monetary/representation/amount.rs`; FC-027 `src/monetary/arithmetic/addition.rs`; FC-028 `src/monetary/arithmetic/subtraction.rs`; FC-034 `src/monetary/conversion/quantized.rs`

Route E. Preserve current interface and qualify policy and compatibility.

Acceptance inherited from Batch 209: Proposed contract and acceptance: Preserve exact signed payroll amounts; payroll policy remains domain-owned.

### AC-R032 — periods.rs

Observed: Public re-export dates::month_of.

Existing provider declarations: FC-147 `src/dates.rs`

Existing design targets: FC-075 `src/temporal/civil_date.rs`; FC-079 `src/temporal/interval.rs`; FC-080 `src/temporal/parsing.rs`

Route E. Preserve current interface and qualify policy and compatibility.

Acceptance inherited from Batch 209: Proposed contract and acceptance: Preserve public signature and invalid-date semantics; closing policy remains Accounting.

### AC-R033 — progress.rs

Observed: Money; five parse-error zero substitutions.

Existing provider declarations: FC-153 `src/money.rs`; FC-156 `src/lib.rs`

Existing design targets: FC-024 `src/monetary/representation/amount.rs`; FC-002 `src/numeric/decimal/parsing.rs`; FC-067 `src/primitives/values/presence.rs`; FC-069 `src/accumulation/sum.rs`

Route A. Correct consumer Result/Option handling after verifying caller error mapping.

Acceptance inherited from Batch 209: Consumer-side acceptance: Propagate existing parse errors or explicitly mark incomplete; test malformed, absent and genuine zero separately.

### AC-R034 — revenue_recognition.rs

Observed: Money; allocation and recognition declarations.

Existing provider declarations: FC-153 `src/money.rs`; FC-156 `src/lib.rs`

Existing design targets: FC-024 `src/monetary/representation/amount.rs`; FC-035 `src/monetary/allocation/proportional.rs`; FC-036 `src/monetary/allocation/weighted.rs`; FC-037 `src/monetary/allocation/remainder.rs`; FC-038 `src/monetary/allocation/reconciliation.rs`

Route B. Block strict migration until existing designed provider and wire contracts are qualified.

Acceptance inherited from Batch 209: Consumer-side acceptance: Qualify existing allocation contract before use; test signed conservation, residual and empty obligations; recognition remains Accounting.

### AC-R035 — standards.rs

Observed: No explicit Common reference; catalogue and policy declarations.

Existing provider declarations: None directly established; do not infer dependency.

Existing design targets: No direct binding admitted; inspect indirect calls and ownership.

Route B. Block strict migration until existing designed provider and wire contracts are qualified.

Acceptance inherited from Batch 209: Consumer-side acceptance: Map reference identifiers and editions to established Common standards design; retain organisation policies; no duplicate foundational registry.

### AC-R036 — stock_adjustments.rs

Observed: Money reference after cfg(test).

Existing provider declarations: FC-153 `src/money.rs`; FC-156 `src/lib.rs`

Existing design targets: FC-024 `src/monetary/representation/amount.rs`; FC-030 `src/monetary/arithmetic/multiplication.rs`; FC-034 `src/monetary/conversion/quantized.rs`

Route C. Verify import scope; no production dependency inferred.

Acceptance inherited from Batch 209: Consumer-side acceptance: Classify as test-scope lexical evidence; verify exact stock adjustment valuation and indirect production dependencies.

### AC-R037 — subsidiary_journals.rs

Observed: Money; days_between unwrap_or(0).

Existing provider declarations: FC-153 `src/money.rs`; FC-156 `src/lib.rs`; FC-147 `src/dates.rs`

Existing design targets: FC-024 `src/monetary/representation/amount.rs`; FC-075 `src/temporal/civil_date.rs`; FC-077 `src/temporal/duration.rs`; FC-080 `src/temporal/parsing.rs`

Route A. Correct consumer Result/Option handling after verifying caller error mapping.

Acceptance inherited from Batch 209: Consumer-side acceptance: Handle existing optional date result in Accounting; reject invalid date or mark incomplete, distinguish same-day zero.

### AC-R038 — suspense.rs

Observed: Money; suspense interfaces.

Existing provider declarations: FC-153 `src/money.rs`; FC-156 `src/lib.rs`

Existing design targets: FC-024 `src/monetary/representation/amount.rs`; FC-028 `src/monetary/arithmetic/subtraction.rs`; FC-029 `src/monetary/arithmetic/comparison.rs`

Route E. Preserve current interface and qualify policy and compatibility.

Acceptance inherited from Batch 209: Consumer-side acceptance: Test exact signed discrepancy and clearing; retain financial interpretation in Accounting.

### AC-R039 — tax.rs

Observed: Money; absent debit/credit map defaults.

Existing provider declarations: FC-153 `src/money.rs`; FC-156 `src/lib.rs`

Existing design targets: FC-024 `src/monetary/representation/amount.rs`; FC-067 `src/primitives/values/presence.rs`; FC-069 `src/accumulation/sum.rs`

Route E. Preserve current interface and qualify policy and compatibility.

Acceptance inherited from Batch 209: Consumer-side acceptance: Qualify completeness before accepting absent map entries as zero; test genuine empty aggregate and malformed evidence separately.

### AC-R040 — tax_ledger.rs

Observed: Money; tax ledger and settlement interfaces.

Existing provider declarations: FC-153 `src/money.rs`; FC-156 `src/lib.rs`

Existing design targets: FC-024 `src/monetary/representation/amount.rs`; FC-027 `src/monetary/arithmetic/addition.rs`; FC-028 `src/monetary/arithmetic/subtraction.rs`; FC-034 `src/monetary/conversion/quantized.rs`

Route E. Preserve current interface and qualify policy and compatibility.

Acceptance inherited from Batch 209: Consumer-side acceptance: Test exact signed settlement and residual; preserve domain and Ledger Core authority.

### AC-R041 — taxes.rs

Observed: Money; tax configuration and computation declarations. Import precedes test declaration.

Existing provider declarations: FC-153 `src/money.rs`; FC-156 `src/lib.rs`

Existing design targets: FC-024 `src/monetary/representation/amount.rs`; FC-010 `src/numeric/fractions/percentage.rs`; FC-030 `src/monetary/arithmetic/multiplication.rs`; FC-034 `src/monetary/conversion/quantized.rs`

Route B. Block strict migration until existing designed provider and wire contracts are qualified.

Acceptance inherited from Batch 209: Consumer acceptance: Use existing exact Money, qualified rate and rounding contracts; statutory rules stay with taxation/regulatory authorities. Test invalid rates, signed adjustments, rounding residual and edition applicability.

### AC-R042 — trading_account.rs

Observed: Money; generate/list/get declarations. Import precedes test declaration.

Existing provider declarations: FC-153 `src/money.rs`; FC-156 `src/lib.rs`

Existing design targets: FC-024 `src/monetary/representation/amount.rs`; FC-027 `src/monetary/arithmetic/addition.rs`; FC-028 `src/monetary/arithmetic/subtraction.rs`; FC-069 `src/accumulation/sum.rs`

Route E. Preserve current interface and qualify policy and compatibility.

Acceptance inherited from Batch 209: Consumer acceptance: Test exact signed revenue and cost totals, forty-digit values and gross profit; incomplete evidence must not become zero. Accounting owns statement classification.

### AC-R043 — year_end_close.rs

Observed: Money; close_year and list_closed_years declarations. Import precedes test declaration.

Existing provider declarations: FC-153 `src/money.rs`; FC-156 `src/lib.rs`

Existing design targets: FC-024 `src/monetary/representation/amount.rs`; FC-027 `src/monetary/arithmetic/addition.rs`; FC-028 `src/monetary/arithmetic/subtraction.rs`; FC-069 `src/accumulation/sum.rs`; FC-079 `src/temporal/interval.rs`

Route E. Preserve current interface and qualify policy and compatibility.

Acceptance inherited from Batch 209: Consumer acceptance: Test balanced closing entries, duplicate retry, failed commit recovery, historical immutability and reporting without closing. Accounting owns orchestration; Ledger Core owns posting invariants.

## Cutover controls

No use of legacy allocation, JSON ingestion or division as proof of correctness. Preserve Money identity, six-decimal wire edition where applicable, and historical bytes. Existing provider implementation gaps are blockers under existing contracts, not authority to redesign. Require Rust tests, feature/target resolution and independent financial integrity evidence before admission.