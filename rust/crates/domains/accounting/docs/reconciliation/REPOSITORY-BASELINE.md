# Repository baseline and source reconciliation

Pinned commit: `2d52888d0b9532e0b9586e251aad44dc9bfca575`. Repository Manager tree and full Cargo.toml/lib.rs reads. Original design blob `45404e67b84fb97a78f2ea72f032278400e48935` (58,517 bytes).

## Source inventory

The following 44 files exist. Review categories are proposed, not findings of duplication. Every file requires full body and caller review before migration.

| File | Review focus | Status |
|---|---|---|
| `src/accruals.rs` | Calculation boundary | Tree verified; body pending |
| `src/aged_payables.rs` | Statement semantics | Tree verified; body pending |
| `src/aged_receivables.rs` | Statement semantics | Tree verified; body pending |
| `src/ageing.rs` | Calculation boundary | Tree verified; body pending |
| `src/bad_debts.rs` | Policy and evidence | Tree verified; body pending |
| `src/balance_sheet.rs` | Statement semantics | Tree verified; body pending |
| `src/bank_reconciliation.rs` | Policy and evidence | Tree verified; body pending |
| `src/bookkeeping.rs` | Ledger boundary | Tree verified; body pending |
| `src/cash_flow.rs` | Statement semantics | Tree verified; body pending |
| `src/cash_flow_schedule.rs` | Calculation boundary | Tree verified; body pending |
| `src/cashbook.rs` | Ledger boundary | Tree verified; body pending |
| `src/chart.rs` | Ledger boundary | Tree verified; body pending |
| `src/company_accounting.rs` | Domain fact boundary | Tree verified; body pending |
| `src/departments.rs` | Domain fact boundary | Tree verified; body pending |
| `src/depreciation.rs` | Calculation boundary | Tree verified; body pending |
| `src/document_currency.rs` | Policy and evidence | Tree verified; body pending |
| `src/doubtful_debts.rs` | Policy and evidence | Tree verified; body pending |
| `src/exchange.rs` | Calculation boundary | Tree verified; body pending |
| `src/expenses.rs` | Policy and evidence | Tree verified; body pending |
| `src/facts.rs` | Policy and evidence | Tree verified; body pending |
| `src/find.rs` | Policy and evidence | Tree verified; body pending |
| `src/fund_accounting.rs` | Domain fact boundary | Tree verified; body pending |
| `src/fx_balances.rs` | Policy and evidence | Tree verified; body pending |
| `src/fx_revaluation.rs` | Calculation boundary | Tree verified; body pending |
| `src/fx_settlement.rs` | Calculation boundary | Tree verified; body pending |
| `src/ifrs_reports.rs` | Statement semantics | Tree verified; body pending |
| `src/intercompany.rs` | Domain fact boundary | Tree verified; body pending |
| `src/ledger_book.rs` | Ledger boundary | Tree verified; body pending |
| `src/lib.rs` | Policy and evidence | Full read; exports inventoried |
| `src/measures.rs` | Calculation boundary | Tree verified; body pending |
| `src/opening_balances.rs` | Ledger boundary | Tree verified; body pending |
| `src/payroll.rs` | Domain fact boundary | Tree verified; body pending |
| `src/periods.rs` | Policy and evidence | Tree verified; body pending |
| `src/progress.rs` | Policy and evidence | Tree verified; body pending |
| `src/revenue_recognition.rs` | Calculation boundary | Tree verified; body pending |
| `src/standards.rs` | Policy and evidence | Tree verified; body pending |
| `src/stock_adjustments.rs` | Domain fact boundary | Tree verified; body pending |
| `src/subsidiary_journals.rs` | Ledger boundary | Tree verified; body pending |
| `src/suspense.rs` | Ledger boundary | Tree verified; body pending |
| `src/tax.rs` | Domain fact boundary | Tree verified; body pending |
| `src/tax_ledger.rs` | Domain fact boundary | Tree verified; body pending |
| `src/taxes.rs` | Domain fact boundary | Tree verified; body pending |
| `src/trading_account.rs` | Statement semantics | Tree verified; body pending |
| `src/year_end_close.rs` | Policy and evidence | Tree verified; body pending |
