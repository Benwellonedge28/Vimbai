# Batch 029: HTTP route implementation contracts

153 method/handler registration contracts, counted before expansion of same-prefix aliases. They identify checked-in source registrations and proposed behavior, not claims of deployment reachability or a live API test.

| Method | Registered path(s) | Contract |
|---|---|---|
| POST | `/accounting/accounts` and `/records/accounting/accounts` | [create_account](batch-029-routes/accounting-POST-accounts.md) |
| GET | `/accounting/accounts` and `/records/accounting/accounts` | [list_accounts](batch-029-routes/accounting-GET-accounts.md) |
| GET | `/accounting/accounts/:account_number` and `/records/accounting/accounts/:account_number` | [get_account](batch-029-routes/accounting-GET-accounts-account-number.md) |
| PUT | `/accounting/accounts/:account_number` and `/records/accounting/accounts/:account_number` | [update_account](batch-029-routes/accounting-PUT-accounts-account-number.md) |
| DELETE | `/accounting/accounts/:account_number` and `/records/accounting/accounts/:account_number` | [delete_account](batch-029-routes/accounting-DELETE-accounts-account-number.md) |
| GET | `/accounting/accounts/:account_number/period-activity` and `/records/accounting/accounts/:account_number/period-activity` | [period_activity](batch-029-routes/accounting-GET-accounts-account-number-period-activity.md) |
| GET | `/accounting/accounts/:account_number/postings` and `/records/accounting/accounts/:account_number/postings` | [account_postings](batch-029-routes/accounting-GET-accounts-account-number-postings.md) |
| POST | `/accounting/offline-device-quarantines` and `/records/accounting/offline-device-quarantines` | [crate::device_quarantine::quarantine](batch-029-routes/accounting-POST-offline-device-quarantines.md) |
| POST | `/accounting/journal-reviews` and `/records/accounting/journal-reviews` | [crate::journal_workflow::start](batch-029-routes/accounting-POST-journal-reviews.md) |
| POST | `/accounting/journal-reviews/:review_id/:operation` and `/records/accounting/journal-reviews/:review_id/:operation` | [crate::journal_workflow::advance](batch-029-routes/accounting-POST-journal-reviews-review-id-operation.md) |
| POST | `/accounting/journal-entries` and `/records/accounting/journal-entries` | [create_entry](batch-029-routes/accounting-POST-journal-entries.md) |
| GET | `/accounting/journal-entries` and `/records/accounting/journal-entries` | [list_entries](batch-029-routes/accounting-GET-journal-entries.md) |
| POST | `/accounting/journal-delegation-challenges` and `/records/accounting/journal-delegation-challenges` | [crate::journal_delegation::challenge](batch-029-routes/accounting-POST-journal-delegation-challenges.md) |
| POST | `/accounting/delegated-journals` and `/records/accounting/delegated-journals` | [crate::journal_delegation::post_entry](batch-029-routes/accounting-POST-delegated-journals.md) |
| GET | `/accounting/journal-entries/:entry_id` and `/records/accounting/journal-entries/:entry_id` | [get_entry](batch-029-routes/accounting-GET-journal-entries-entry-id.md) |
| PUT | `/accounting/journal-entries/:entry_id` and `/records/accounting/journal-entries/:entry_id` | [update_entry](batch-029-routes/accounting-PUT-journal-entries-entry-id.md) |
| DELETE | `/accounting/journal-entries/:entry_id` and `/records/accounting/journal-entries/:entry_id` | [delete_entry](batch-029-routes/accounting-DELETE-journal-entries-entry-id.md) |
| POST | `/accounting/journal-entries/:entry_id/post` and `/records/accounting/journal-entries/:entry_id/post` | [post_draft](batch-029-routes/accounting-POST-journal-entries-entry-id-post.md) |
| POST | `/accounting/journal-entries/:entry_id/reverse` and `/records/accounting/journal-entries/:entry_id/reverse` | [reverse_entry](batch-029-routes/accounting-POST-journal-entries-entry-id-reverse.md) |
| GET | `/accounting/ledger/integrity` and `/records/accounting/ledger/integrity` | [integrity](batch-029-routes/accounting-GET-ledger-integrity.md) |
| GET | `/accounting/ledger/checkpoint-candidate` and `/records/accounting/ledger/checkpoint-candidate` | [checkpoint_candidate](batch-029-routes/accounting-GET-ledger-checkpoint-candidate.md) |
| GET | `/accounting/ledger/recovery-readiness` and `/records/accounting/ledger/recovery-readiness` | [recovery_readiness](batch-029-routes/accounting-GET-ledger-recovery-readiness.md) |
| GET | `/accounting/tax` and `/records/accounting/tax` | [tax_due](batch-029-routes/accounting-GET-tax.md) |
| GET | `/accounting/tax-ledger` and `/records/accounting/tax-ledger` | [tax_ledger](batch-029-routes/accounting-GET-tax-ledger.md) |
| POST | `/accounting/tax-ledger/settle` and `/records/accounting/tax-ledger/settle` | [settle_tax](batch-029-routes/accounting-POST-tax-ledger-settle.md) |
| POST | `/accounting/bank-reconciliation/match` and `/records/accounting/bank-reconciliation/match` | [reconcile_bank](batch-029-routes/accounting-POST-bank-reconciliation-match.md) |
| GET | `/accounting/aged-receivables` and `/records/accounting/aged-receivables` | [list_aged_receivables](batch-029-routes/accounting-GET-aged-receivables.md) |
| GET | `/accounting/aged-payables` and `/records/accounting/aged-payables` | [list_aged_payables](batch-029-routes/accounting-GET-aged-payables.md) |
| GET | `/accounting/progress` and `/records/accounting/progress` | [progress](batch-029-routes/accounting-GET-progress.md) |
| POST | `/accounting/taxes` and `/records/accounting/taxes` | [save_tax](batch-029-routes/accounting-POST-taxes.md) |
| GET | `/accounting/taxes` and `/records/accounting/taxes` | [list_taxes](batch-029-routes/accounting-GET-taxes.md) |
| POST | `/accounting/taxes/seed` and `/records/accounting/taxes/seed` | [seed_taxes](batch-029-routes/accounting-POST-taxes-seed.md) |
| POST | `/accounting/taxes/compute` and `/records/accounting/taxes/compute` | [compute_tax](batch-029-routes/accounting-POST-taxes-compute.md) |
| POST | `/accounting/taxes/retire` and `/records/accounting/taxes/retire` | [retire_tax](batch-029-routes/accounting-POST-taxes-retire.md) |
| POST | `/accounting/closed-periods` and `/records/accounting/closed-periods` | [close_period](batch-029-routes/accounting-POST-closed-periods.md) |
| GET | `/accounting/closed-periods` and `/records/accounting/closed-periods` | [closed_periods](batch-029-routes/accounting-GET-closed-periods.md) |
| GET | `/accounting/measures` and `/records/accounting/measures` | [list_measures](batch-029-routes/accounting-GET-measures.md) |
| POST | `/accounting/measures` and `/records/accounting/measures` | [create_measure](batch-029-routes/accounting-POST-measures.md) |
| POST | `/accounting/measures/standard` and `/records/accounting/measures/standard` | [install_standard_measures](batch-029-routes/accounting-POST-measures-standard.md) |
| DELETE | `/accounting/measures/:name` and `/records/accounting/measures/:name` | [delete_measure](batch-029-routes/accounting-DELETE-measures-name.md) |
| POST | `/accounting/facts` and `/records/accounting/facts` | [record_fact](batch-029-routes/accounting-POST-facts.md) |
| POST | `/accounting/closed-periods/reopen` and `/records/accounting/closed-periods/reopen` | [reopen_period](batch-029-routes/accounting-POST-closed-periods-reopen.md) |
| POST | `/accounting/fx-settlement` and `/records/accounting/fx-settlement` | [settle_foreign](batch-029-routes/accounting-POST-fx-settlement.md) |
| POST | `/accounting/fx-revaluation` and `/records/accounting/fx-revaluation` | [revalue_foreign](batch-029-routes/accounting-POST-fx-revaluation.md) |
| GET | `/accounting/fx-balances` and `/records/accounting/fx-balances` | [fx_balances](batch-029-routes/accounting-GET-fx-balances.md) |
| POST | `/accounting/fx-difference` and `/records/accounting/fx-difference` | [fx_difference](batch-029-routes/accounting-POST-fx-difference.md) |
| GET | `/accounting/exchange-differences` and `/records/accounting/exchange-differences` | [exchange_differences](batch-029-routes/accounting-GET-exchange-differences.md) |
| GET | `/accounting/ledgers/:account_number` and `/records/accounting/ledgers/:account_number` | [ledger](batch-029-routes/accounting-GET-ledgers-account-number.md) |
| POST | `/accounting/sales-journal` and `/records/accounting/sales-journal` | [create_sale](batch-029-routes/accounting-POST-sales-journal.md) |
| GET | `/accounting/sales-journal` and `/records/accounting/sales-journal` | [list_sales](batch-029-routes/accounting-GET-sales-journal.md) |
| GET | `/accounting/sales-journal/:entry_id` and `/records/accounting/sales-journal/:entry_id` | [get_sale](batch-029-routes/accounting-GET-sales-journal-entry-id.md) |
| POST | `/accounting/purchases-journal` and `/records/accounting/purchases-journal` | [create_purchase](batch-029-routes/accounting-POST-purchases-journal.md) |
| GET | `/accounting/purchases-journal` and `/records/accounting/purchases-journal` | [list_purchases](batch-029-routes/accounting-GET-purchases-journal.md) |
| POST | `/accounting/expenses-journal` and `/records/accounting/expenses-journal` | [create_expense](batch-029-routes/accounting-POST-expenses-journal.md) |
| GET | `/accounting/expenses-journal` and `/records/accounting/expenses-journal` | [list_expenses](batch-029-routes/accounting-GET-expenses-journal.md) |
| GET | `/accounting/find` and `/records/accounting/find` | [find_in_the_book](batch-029-routes/accounting-GET-find.md) |
| POST | `/accounting/doubtful-debts` and `/records/accounting/doubtful-debts` | [provide_for_doubtful_debts](batch-029-routes/accounting-POST-doubtful-debts.md) |
| GET | `/accounting/doubtful-debts` and `/records/accounting/doubtful-debts` | [list_doubtful_debt_provisions](batch-029-routes/accounting-GET-doubtful-debts.md) |
| POST | `/accounting/year-end-close` and `/records/accounting/year-end-close` | [close_the_year](batch-029-routes/accounting-POST-year-end-close.md) |
| GET | `/accounting/year-end-close` and `/records/accounting/year-end-close` | [list_closed_years](batch-029-routes/accounting-GET-year-end-close.md) |
| POST | `/accounting/stock-adjustments` and `/records/accounting/stock-adjustments` | [adjust_stock](batch-029-routes/accounting-POST-stock-adjustments.md) |
| GET | `/accounting/stock-adjustments` and `/records/accounting/stock-adjustments` | [list_stock_adjustments](batch-029-routes/accounting-GET-stock-adjustments.md) |
| POST | `/accounting/suspense/clear` and `/records/accounting/suspense/clear` | [clear_from_suspense](batch-029-routes/accounting-POST-suspense-clear.md) |
| POST | `/accounting/bad-debts` and `/records/accounting/bad-debts` | [write_off_bad_debt](batch-029-routes/accounting-POST-bad-debts.md) |
| GET | `/accounting/bad-debts` and `/records/accounting/bad-debts` | [list_bad_debts](batch-029-routes/accounting-GET-bad-debts.md) |
| POST | `/accounting/opening-balances` and `/records/accounting/opening-balances` | [post_opening_balances](batch-029-routes/accounting-POST-opening-balances.md) |
| GET | `/accounting/opening-balances` and `/records/accounting/opening-balances` | [read_opening_balances](batch-029-routes/accounting-GET-opening-balances.md) |
| POST | `/accounting/accruals` and `/records/accounting/accruals` | [record_accrual](batch-029-routes/accounting-POST-accruals.md) |
| GET | `/accounting/accruals` and `/records/accounting/accruals` | [list_accruals](batch-029-routes/accounting-GET-accruals.md) |
| POST | `/accounting/accruals/reverse` and `/records/accounting/accruals/reverse` | [reverse_accrual](batch-029-routes/accounting-POST-accruals-reverse.md) |
| POST | `/accounting/prepayments` and `/records/accounting/prepayments` | [record_prepayment](batch-029-routes/accounting-POST-prepayments.md) |
| GET | `/accounting/prepayments` and `/records/accounting/prepayments` | [list_prepayments](batch-029-routes/accounting-GET-prepayments.md) |
| POST | `/accounting/prepayments/release` and `/records/accounting/prepayments/release` | [release_prepayment](batch-029-routes/accounting-POST-prepayments-release.md) |
| POST | `/accounting/depreciation` and `/records/accounting/depreciation` | [post_depreciation_month](batch-029-routes/accounting-POST-depreciation.md) |
| GET | `/accounting/depreciation` and `/records/accounting/depreciation` | [list_depreciation_posted](batch-029-routes/accounting-GET-depreciation.md) |
| POST | `/accounting/depreciation/one` and `/records/accounting/depreciation/one` | [post_depreciation_entry](batch-029-routes/accounting-POST-depreciation-one.md) |
| GET | `/accounting/depreciation/unposted` and `/records/accounting/depreciation/unposted` | [unposted_depreciation](batch-029-routes/accounting-GET-depreciation-unposted.md) |
| POST | `/accounting/payroll` and `/records/accounting/payroll` | [post_payroll](batch-029-routes/accounting-POST-payroll.md) |
| GET | `/accounting/payroll` and `/records/accounting/payroll` | [list_payroll](batch-029-routes/accounting-GET-payroll.md) |
| POST | `/accounting/cash-receipts-journal` and `/records/accounting/cash-receipts-journal` | [create_receipt](batch-029-routes/accounting-POST-cash-receipts-journal.md) |
| GET | `/accounting/cash-receipts-journal` and `/records/accounting/cash-receipts-journal` | [list_receipts](batch-029-routes/accounting-GET-cash-receipts-journal.md) |
| POST | `/accounting/cash-disbursements-journal` and `/records/accounting/cash-disbursements-journal` | [create_disbursement](batch-029-routes/accounting-POST-cash-disbursements-journal.md) |
| GET | `/accounting/cash-disbursements-journal` and `/records/accounting/cash-disbursements-journal` | [list_disbursements](batch-029-routes/accounting-GET-cash-disbursements-journal.md) |
| POST | `/accounting/sales-returns-journal` and `/records/accounting/sales-returns-journal` | [create_sales_return](batch-029-routes/accounting-POST-sales-returns-journal.md) |
| POST | `/accounting/purchases-returns-journal` and `/records/accounting/purchases-returns-journal` | [create_purchases_return](batch-029-routes/accounting-POST-purchases-returns-journal.md) |
| POST | `/accounting/vendor-bills` and `/records/accounting/vendor-bills` | [create_vendor_bill](batch-029-routes/accounting-POST-vendor-bills.md) |
| GET | `/accounting/vendor-bills` and `/records/accounting/vendor-bills` | [list_vendor_bills](batch-029-routes/accounting-GET-vendor-bills.md) |
| GET | `/accounting/subsidiary-ledgers/accounts-receivable` and `/records/accounting/subsidiary-ledgers/accounts-receivable` | [receivables](batch-029-routes/accounting-GET-subsidiary-ledgers-accounts-receivable.md) |
| GET | `/accounting/subsidiary-ledgers/accounts-payable` and `/records/accounting/subsidiary-ledgers/accounts-payable` | [payables](batch-029-routes/accounting-GET-subsidiary-ledgers-accounts-payable.md) |
| GET | `/accounting/subsidiary-ledgers/fixed-assets` and `/records/accounting/subsidiary-ledgers/fixed-assets` | [fixed_asset_ledger](batch-029-routes/accounting-GET-subsidiary-ledgers-fixed-assets.md) |
| GET | `/accounting/subsidiary-ledgers/inventory` and `/records/accounting/subsidiary-ledgers/inventory` | [inventory](batch-029-routes/accounting-GET-subsidiary-ledgers-inventory.md) |
| POST | `/accounting/petty-cash-funds` and `/records/accounting/petty-cash-funds` | [create_petty_cash_fund](batch-029-routes/accounting-POST-petty-cash-funds.md) |
| GET | `/accounting/petty-cash-funds` and `/records/accounting/petty-cash-funds` | [list_petty_cash_funds](batch-029-routes/accounting-GET-petty-cash-funds.md) |
| POST | `/accounting/petty-cash-entries` and `/records/accounting/petty-cash-entries` | [create_petty_cash_entry](batch-029-routes/accounting-POST-petty-cash-entries.md) |
| GET | `/accounting/petty-cash-entries` and `/records/accounting/petty-cash-entries` | [list_petty_cash_entries](batch-029-routes/accounting-GET-petty-cash-entries.md) |
| POST | `/accounting/bank-reconciliation` and `/records/accounting/bank-reconciliation` | [create_reconciliation](batch-029-routes/accounting-POST-bank-reconciliation.md) |
| GET | `/accounting/bank-reconciliation` and `/records/accounting/bank-reconciliation` | [list_reconciliations](batch-029-routes/accounting-GET-bank-reconciliation.md) |
| GET | `/accounting/bank-reconciliation/latest/:bank_account` and `/records/accounting/bank-reconciliation/latest/:bank_account` | [latest_reconciliation](batch-029-routes/accounting-GET-bank-reconciliation-latest-bank-account.md) |
| POST | `/accounting/statements-of-affairs` and `/records/accounting/statements-of-affairs` | [create_statement](batch-029-routes/accounting-POST-statements-of-affairs.md) |
| GET | `/accounting/statements-of-affairs` and `/records/accounting/statements-of-affairs` | [list_statements](batch-029-routes/accounting-GET-statements-of-affairs.md) |
| GET | `/accounting/statements-of-affairs/:as_of_date` and `/records/accounting/statements-of-affairs/:as_of_date` | [statement_on](batch-029-routes/accounting-GET-statements-of-affairs-as-of-date.md) |
| POST | `/accounting/capital-calculations` and `/records/accounting/capital-calculations` | [create_capital](batch-029-routes/accounting-POST-capital-calculations.md) |
| GET | `/accounting/capital-calculations` and `/records/accounting/capital-calculations` | [list_capital](batch-029-routes/accounting-GET-capital-calculations.md) |
| GET | `/accounting/capital-calculations/:calc_id` and `/records/accounting/capital-calculations/:calc_id` | [get_capital](batch-029-routes/accounting-GET-capital-calculations-calc-id.md) |
| POST | `/accounting/control-accounts` and `/records/accounting/control-accounts` | [create_control](batch-029-routes/accounting-POST-control-accounts.md) |
| GET | `/accounting/control-accounts` and `/records/accounting/control-accounts` | [list_control](batch-029-routes/accounting-GET-control-accounts.md) |
| POST | `/accounting/receipts-payments` and `/records/accounting/receipts-payments` | [create_receipts_payments](batch-029-routes/accounting-POST-receipts-payments.md) |
| GET | `/accounting/receipts-payments` and `/records/accounting/receipts-payments` | [list_receipts_payments](batch-029-routes/accounting-GET-receipts-payments.md) |
| POST | `/accounting/single-entry-conversions` and `/records/accounting/single-entry-conversions` | [create_conversion](batch-029-routes/accounting-POST-single-entry-conversions.md) |
| GET | `/accounting/single-entry-conversions` and `/records/accounting/single-entry-conversions` | [list_conversions](batch-029-routes/accounting-GET-single-entry-conversions.md) |
| POST | `/accounting/profit-estimations` and `/records/accounting/profit-estimations` | [create_estimation](batch-029-routes/accounting-POST-profit-estimations.md) |
| GET | `/accounting/profit-estimations` and `/records/accounting/profit-estimations` | [list_estimations](batch-029-routes/accounting-GET-profit-estimations.md) |
| GET | `/accounting/general-ledger` and `/records/accounting/general-ledger` | [general_ledger](batch-029-routes/accounting-GET-general-ledger.md) |
| GET | `/accounting/trial-balance` and `/records/accounting/trial-balance` | [trial_balance](batch-029-routes/accounting-GET-trial-balance.md) |
| GET | `/accounting/income-statement` and `/records/accounting/income-statement` | [income_statement](batch-029-routes/accounting-GET-income-statement.md) |
| GET | `/accounting/balance-sheet` and `/records/accounting/balance-sheet` | [balance_sheet](batch-029-routes/accounting-GET-balance-sheet.md) |
| GET | `/accounting/cash-flow` and `/records/accounting/cash-flow` | [cash_flow](batch-029-routes/accounting-GET-cash-flow.md) |
| GET | `/accounting-standards/standards` and `/records/accounting-standards/standards` | [list_standards](batch-029-routes/standards-GET-standards.md) |
| GET | `/accounting-standards/standards/comparison` and `/records/accounting-standards/standards/comparison` | [compare_standards](batch-029-routes/standards-GET-standards-comparison.md) |
| GET | `/accounting-standards/standards/categories` and `/records/accounting-standards/standards/categories` | [standard_categories](batch-029-routes/standards-GET-standards-categories.md) |
| GET | `/accounting-standards/standards/:standard_type` and `/records/accounting-standards/standards/:standard_type` | [get_standard](batch-029-routes/standards-GET-standards-standard-type.md) |
| GET | `/accounting-standards/standards/:standard_type/requirements` and `/records/accounting-standards/standards/:standard_type/requirements` | [standard_requirements](batch-029-routes/standards-GET-standards-standard-type-requirements.md) |
| GET | `/accounting-standards/standards/:standard_type/disclosure-requirements` and `/records/accounting-standards/standards/:standard_type/disclosure-requirements` | [disclosure_requirements](batch-029-routes/standards-GET-standards-standard-type-disclosure-requirements.md) |
| GET | `/accounting-standards/standards/:standard_type/measurement-guide` and `/records/accounting-standards/standards/:standard_type/measurement-guide` | [measurement_guide](batch-029-routes/standards-GET-standards-standard-type-measurement-guide.md) |
| GET | `/accounting-standards/standards/:standard_type/account-mapping` and `/records/accounting-standards/standards/:standard_type/account-mapping` | [account_mappings](batch-029-routes/standards-GET-standards-standard-type-account-mapping.md) |
| POST | `/accounting-standards/standards/:standard_type/account-mapping` and `/records/accounting-standards/standards/:standard_type/account-mapping` | [add_account_mapping](batch-029-routes/standards-POST-standards-standard-type-account-mapping.md) |
| POST | `/accounting-standards/organizations/:organization_id/configuration` and `/records/accounting-standards/organizations/:organization_id/configuration` | [configure_organization](batch-029-routes/standards-POST-organizations-organization-id-configuration.md) |
| GET | `/accounting-standards/organizations/:organization_id/configuration` and `/records/accounting-standards/organizations/:organization_id/configuration` | [get_configuration](batch-029-routes/standards-GET-organizations-organization-id-configuration.md) |
| PUT | `/accounting-standards/organizations/:organization_id/configuration` and `/records/accounting-standards/organizations/:organization_id/configuration` | [update_configuration](batch-029-routes/standards-PUT-organizations-organization-id-configuration.md) |
| POST | `/accounting-standards/organizations/:organization_id/standards/:standard_type/activate` and `/records/accounting-standards/organizations/:organization_id/standards/:standard_type/activate` | [activate_standard](batch-029-routes/standards-POST-organizations-organization-id-standards-standard-type-activate.md) |
| POST | `/accounting-standards/organizations/:organization_id/standards/:standard_type/deactivate` and `/records/accounting-standards/organizations/:organization_id/standards/:standard_type/deactivate` | [deactivate_standard](batch-029-routes/standards-POST-organizations-organization-id-standards-standard-type-deactivate.md) |
| POST | `/accounting-standards/organizations/:organization_id/policies` and `/records/accounting-standards/organizations/:organization_id/policies` | [create_policy](batch-029-routes/standards-POST-organizations-organization-id-policies.md) |
| GET | `/accounting-standards/organizations/:organization_id/policies` and `/records/accounting-standards/organizations/:organization_id/policies` | [list_policies](batch-029-routes/standards-GET-organizations-organization-id-policies.md) |
| GET | `/accounting-standards/organizations/:organization_id/policies/:policy_area` and `/records/accounting-standards/organizations/:organization_id/policies/:policy_area` | [policy_for_area](batch-029-routes/standards-GET-organizations-organization-id-policies-policy-area.md) |
| POST | `/accounting-standards/organizations/:organization_id/compliance/check` and `/records/accounting-standards/organizations/:organization_id/compliance/check` | [run_compliance_check](batch-029-routes/standards-POST-organizations-organization-id-compliance-check.md) |
| GET | `/accounting-standards/organizations/:organization_id/compliance/history` and `/records/accounting-standards/organizations/:organization_id/compliance/history` | [compliance_history](batch-029-routes/standards-GET-organizations-organization-id-compliance-history.md) |
| GET | `/bank-feed/` | [root](batch-029-routes/bank-GET-bank-feed.md) |
| GET | `/bank-feed/connections` | [list_connections](batch-029-routes/bank-GET-bank-feed-connections.md) |
| POST | `/bank-feed/connections` | [post_connection](batch-029-routes/bank-POST-bank-feed-connections.md) |
| GET | `/bank-feed/connections/:connection_id` | [get_connection](batch-029-routes/bank-GET-bank-feed-connections-connection-id.md) |
| DELETE | `/bank-feed/connections/:connection_id` | [delete_connection](batch-029-routes/bank-DELETE-bank-feed-connections-connection-id.md) |
| GET | `/bank-feed/connections/:connection_id/balance` | [connection_balance](batch-029-routes/bank-GET-bank-feed-connections-connection-id-balance.md) |
| GET | `/bank-feed/rules` | [list_rules](batch-029-routes/bank-GET-bank-feed-rules.md) |
| POST | `/bank-feed/rules` | [post_rule](batch-029-routes/bank-POST-bank-feed-rules.md) |
| PUT | `/bank-feed/rules/:rule_id` | [put_rule](batch-029-routes/bank-PUT-bank-feed-rules-rule-id.md) |
| DELETE | `/bank-feed/rules/:rule_id` | [delete_rule](batch-029-routes/bank-DELETE-bank-feed-rules-rule-id.md) |
| GET | `/bank-feed/transactions/:transaction_id` | [get_transaction](batch-029-routes/bank-GET-bank-feed-transactions-transaction-id.md) |
| POST | `/bank-feed/transactions/:transaction_id/reconcile` | [reconcile_transaction](batch-029-routes/bank-POST-bank-feed-transactions-transaction-id-reconcile.md) |
| POST | `/bank-feed/sync/start` | [start_sync](batch-029-routes/bank-POST-bank-feed-sync-start.md) |
| GET | `/bank-feed/sync/history` | [sync_history](batch-029-routes/bank-GET-bank-feed-sync-history.md) |
| GET | `/bank-feed/sync/:sync_id` | [get_sync](batch-029-routes/bank-GET-bank-feed-sync-sync-id.md) |
| POST | `/bank-feed/webhooks/:provider` | [webhook](batch-029-routes/bank-POST-bank-feed-webhooks-provider.md) |
| GET | `/bank-feed/statistics` | [statistics](batch-029-routes/bank-GET-bank-feed-statistics.md) |
