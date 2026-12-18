# Accounting declaration coverage across Batches 023–025

This inventory counts syntactically visible `pub fn` and `pub async fn` declarations in pinned Accounting source files. It excludes trait declarations, pub(crate), re-exports, generated symbols and implicit public interfaces. It does not prove reachability, live behaviour, runtime qualification or completeness of other crates. The Accounting master remains unchanged except the additive reconciliations.

**289 declarations across 44 pinned Accounting Rust source files**. Files with zero counted declarations remain in the inventory.
| Pinned source | Public function declarations | Linked contracts |
|---|---:|---:|
| [rust/crates/domains/accounting/src/accruals.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/accruals.rs) | 10 | 10 |
| [rust/crates/domains/accounting/src/aged_payables.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/aged_payables.rs) | 1 | 1 |
| [rust/crates/domains/accounting/src/aged_receivables.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/aged_receivables.rs) | 1 | 1 |
| [rust/crates/domains/accounting/src/ageing.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/ageing.rs) | 0 | 0 |
| [rust/crates/domains/accounting/src/bad_debts.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/bad_debts.rs) | 2 | 2 |
| [rust/crates/domains/accounting/src/balance_sheet.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/balance_sheet.rs) | 5 | 5 |
| [rust/crates/domains/accounting/src/bank_reconciliation.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/bank_reconciliation.rs) | 1 | 1 |
| [rust/crates/domains/accounting/src/bookkeeping.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/bookkeeping.rs) | 22 | 22 |
| [rust/crates/domains/accounting/src/cash_flow.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/cash_flow.rs) | 3 | 3 |
| [rust/crates/domains/accounting/src/cash_flow_schedule.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/cash_flow_schedule.rs) | 9 | 9 |
| [rust/crates/domains/accounting/src/cashbook.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/cashbook.rs) | 21 | 21 |
| [rust/crates/domains/accounting/src/chart.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/chart.rs) | 3 | 3 |
| [rust/crates/domains/accounting/src/company_accounting.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/company_accounting.rs) | 21 | 21 |
| [rust/crates/domains/accounting/src/departments.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/departments.rs) | 20 | 20 |
| [rust/crates/domains/accounting/src/depreciation.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/depreciation.rs) | 5 | 5 |
| [rust/crates/domains/accounting/src/document_currency.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/document_currency.rs) | 2 | 2 |
| [rust/crates/domains/accounting/src/doubtful_debts.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/doubtful_debts.rs) | 2 | 2 |
| [rust/crates/domains/accounting/src/exchange.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/exchange.rs) | 2 | 2 |
| [rust/crates/domains/accounting/src/expenses.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/expenses.rs) | 3 | 3 |
| [rust/crates/domains/accounting/src/facts.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/facts.rs) | 1 | 1 |
| [rust/crates/domains/accounting/src/find.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/find.rs) | 1 | 1 |
| [rust/crates/domains/accounting/src/fund_accounting.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/fund_accounting.rs) | 6 | 6 |
| [rust/crates/domains/accounting/src/fx_balances.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/fx_balances.rs) | 4 | 4 |
| [rust/crates/domains/accounting/src/fx_revaluation.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/fx_revaluation.rs) | 5 | 5 |
| [rust/crates/domains/accounting/src/fx_settlement.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/fx_settlement.rs) | 5 | 5 |
| [rust/crates/domains/accounting/src/ifrs_reports.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/ifrs_reports.rs) | 6 | 6 |
| [rust/crates/domains/accounting/src/intercompany.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/intercompany.rs) | 6 | 6 |
| [rust/crates/domains/accounting/src/ledger_book.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/ledger_book.rs) | 35 | 35 |
| [rust/crates/domains/accounting/src/lib.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/lib.rs) | 0 | 0 |
| [rust/crates/domains/accounting/src/measures.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/measures.rs) | 5 | 5 |
| [rust/crates/domains/accounting/src/opening_balances.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/opening_balances.rs) | 3 | 3 |
| [rust/crates/domains/accounting/src/payroll.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/payroll.rs) | 2 | 2 |
| [rust/crates/domains/accounting/src/periods.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/periods.rs) | 10 | 10 |
| [rust/crates/domains/accounting/src/progress.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/progress.rs) | 1 | 1 |
| [rust/crates/domains/accounting/src/revenue_recognition.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/revenue_recognition.rs) | 7 | 7 |
| [rust/crates/domains/accounting/src/standards.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/standards.rs) | 20 | 20 |
| [rust/crates/domains/accounting/src/stock_adjustments.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/stock_adjustments.rs) | 2 | 2 |
| [rust/crates/domains/accounting/src/subsidiary_journals.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/subsidiary_journals.rs) | 17 | 17 |
| [rust/crates/domains/accounting/src/suspense.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/suspense.rs) | 3 | 3 |
| [rust/crates/domains/accounting/src/tax.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/tax.rs) | 1 | 1 |
| [rust/crates/domains/accounting/src/tax_ledger.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/tax_ledger.rs) | 2 | 2 |
| [rust/crates/domains/accounting/src/taxes.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/taxes.rs) | 9 | 9 |
| [rust/crates/domains/accounting/src/trading_account.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/trading_account.rs) | 3 | 3 |
| [rust/crates/domains/accounting/src/year_end_close.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/year_end_close.rs) | 2 | 2 |
