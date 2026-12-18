# Batch 030: service and alias compatibility contracts

178 groups by shared declared handler, HTTP method and selector; 282 unique literal method/path registrations in 11 selected families. Shared handler is not proof of equal runtime behavior. Test status: NotRun.

| Contract | Registered addresses |
|---|---|
| [GET product_costs](batch-030-routes/costing-get-product_costs.md) | `/records/absorption-costing/product-costs`, `/absorption-costing/product-costs` |
| [POST keep_product_cost](batch-030-routes/costing-post-keep_product_cost.md) | `/records/absorption-costing/product-costs`, `/absorption-costing/product-costs` |
| [GET latest_product_cost](batch-030-routes/costing-get-latest_product_cost.md) | `/records/absorption-costing/product-costs/:product_id/latest`, `/absorption-costing/product-costs/:product_id/latest` |
| [GET stock_valuation](batch-030-routes/costing-get-stock_valuation.md) | `/records/absorption-costing/stock-valuation`, `/absorption-costing/stock-valuation` |
| [POST open_job](batch-030-routes/costing-post-open_job.md) | `/records/job-costing/jobs`, `/job-costing/jobs` |
| [GET company_jobs](batch-030-routes/costing-get-company_jobs.md) | `/records/job-costing/jobs/:company_id`, `/job-costing/jobs/:company_id` |
| [GET company_profitability](batch-030-routes/costing-get-company_profitability.md) | `/records/job-costing/jobs/:company_id/profitability`, `/job-costing/jobs/:company_id/profitability` |
| [POST charge_cost](batch-030-routes/costing-post-charge_cost.md) | `/records/job-costing/jobs/:job_id/costs`, `/job-costing/jobs/:job_id/costs` |
| [GET fixed_assets](batch-030-routes/assets-get-fixed_assets.md) | `/records/fixed-assets-register/assets`, `/fixed-assets-register/assets` |
| [POST register_asset](batch-030-routes/assets-post-register_asset.md) | `/records/fixed-assets-register/assets`, `/records/fixed-assets-schedule/assets`, `/fixed-assets-register/assets`, `/fixed-assets-schedule/assets` |
| [GET one_fixed_asset](batch-030-routes/assets-get-one_fixed_asset.md) | `/records/fixed-assets-register/assets/:asset_id`, `/records/fixed-assets-schedule/assets/:asset_id`, `/fixed-assets-register/assets/:asset_id`, `/fixed-assets-schedule/assets/:asset_id` |
| [POST depreciate_asset](batch-030-routes/assets-post-depreciate_asset.md) | `/records/fixed-assets-register/assets/:asset_id/depreciate`, `/fixed-assets-register/assets/:asset_id/depreciate` |
| [GET asset_depreciation](batch-030-routes/assets-get-asset_depreciation.md) | `/records/fixed-assets-register/assets/:asset_id/depreciation`, `/fixed-assets-register/assets/:asset_id/depreciation` |
| [POST dispose_fixed_asset](batch-030-routes/assets-post-dispose_fixed_asset.md) | `/records/fixed-assets-register/assets/:asset_id/dispose`, `/fixed-assets-register/assets/:asset_id/dispose` |
| [GET fixed_asset_summary](batch-030-routes/assets-get-fixed_asset_summary.md) | `/records/fixed-assets-register/summary`, `/fixed-assets-register/summary` |
| [GET schedule_asset_list](batch-030-routes/assets-get-schedule_asset_list.md) | `/records/fixed-assets-schedule/assets`, `/fixed-assets-schedule/assets` |
| [PUT patch_fixed_asset](batch-030-routes/assets-put-patch_fixed_asset.md) | `/records/fixed-assets-schedule/assets/:asset_id`, `/fixed-assets-schedule/assets/:asset_id` |
| [POST asset_schedule](batch-030-routes/assets-post-asset_schedule.md) | `/records/fixed-assets-schedule/schedule/generate`, `/fixed-assets-schedule/schedule/generate` |
| [GET asset_schedule](batch-030-routes/assets-get-asset_schedule.md) | `/records/fixed-assets-schedule/schedule/latest`, `/fixed-assets-schedule/schedule/latest` |
| [GET schedule_summary](batch-030-routes/assets-get-schedule_summary.md) | `/records/fixed-assets-schedule/summary`, `/fixed-assets-schedule/summary` |
| [POST cvp_analysis](batch-030-routes/costing-post-cvp_analysis.md) | `/records/cvp-analysis/analyze`, `/cvp-analysis/analyze` |
| [POST cvp_quick_analysis](batch-030-routes/costing-post-cvp_quick_analysis.md) | `/records/cvp-analysis/quick-analysis`, `/cvp-analysis/quick-analysis` |
| [POST cvp_contribution](batch-030-routes/costing-post-cvp_contribution.md) | `/records/cvp-analysis/contribution`, `/cvp-analysis/contribution` |
| [POST cvp_target_profit](batch-030-routes/costing-post-cvp_target_profit.md) | `/records/cvp-analysis/target-profit`, `/cvp-analysis/target-profit` |
| [POST cvp_multi_product](batch-030-routes/costing-post-cvp_multi_product.md) | `/records/cvp-analysis/multi-product`, `/cvp-analysis/multi-product` |
| [GET cvp_analyses](batch-030-routes/costing-get-cvp_analyses.md) | `/records/cvp-analysis/analyses`, `/cvp-analysis/analyses` |
| [GET cvp_analysis_by_id](batch-030-routes/costing-get-cvp_analysis_by_id.md) | `/records/cvp-analysis/analyses/:analysis_id`, `/cvp-analysis/analyses/:analysis_id` |
| [POST post_document](batch-030-routes/documents-post-post_document.md) | `/document/documents`, `/files` |
| [GET get_documents](batch-030-routes/documents-get-get_documents.md) | `/document/documents`, `/files` |
| [POST post_documents_batch](batch-030-routes/documents-post-post_documents_batch.md) | `/document/documents/batch`, `/files/batch` |
| [POST post_documents_batch_link](batch-030-routes/documents-post-post_documents_batch_link.md) | `/document/documents/batch/link`, `/files/batch/link` |
| [POST post_documents_search](batch-030-routes/documents-post-post_documents_search.md) | `/document/documents/search`, `/files/search` |
| [GET get_document](batch-030-routes/documents-get-get_document.md) | `/document/documents/:document_id`, `/files/:document_id` |
| [PUT put_document](batch-030-routes/documents-put-put_document.md) | `/document/documents/:document_id`, `/files/:document_id` |
| [DELETE delete_document](batch-030-routes/documents-delete-delete_document.md) | `/document/documents/:document_id`, `/files/:document_id` |
| [GET get_document_download](batch-030-routes/documents-get-get_document_download.md) | `/document/documents/:document_id/download`, `/files/:document_id/download` |
| [GET get_document_preview](batch-030-routes/documents-get-get_document_preview.md) | `/document/documents/:document_id/preview`, `/files/:document_id/preview` |
| [POST post_document_ocr](batch-030-routes/documents-post-post_document_ocr.md) | `/document/documents/:document_id/ocr`, `/files/:document_id/ocr` |
| [POST post_document_link](batch-030-routes/documents-post-post_document_link.md) | `/document/documents/:document_id/link`, `/files/:document_id/link` |
| [GET get_document_statistics](batch-030-routes/documents-get-get_document_statistics.md) | `/document/statistics`, `/document-statistics` |
| [POST post_product_cost_calculation](batch-030-routes/costing-post-post_product_cost_calculation.md) | `/absorption-costing/product-costs/calculate`, `/product-costs/calculate` |
| [POST post_overhead_absorption](batch-030-routes/costing-post-post_overhead_absorption.md) | `/absorption-costing/overhead/absorption`, `/overhead/absorption` |
| [POST post_cost_plus](batch-030-routes/costing-post-post_cost_plus.md) | `/absorption-costing/cost-plus`, `/cost-plus` |
| [POST create_financial_document](batch-030-routes/financial-documents-post-create_financial_document.md) | `/documents` |
| [GET get_financial_document](batch-030-routes/financial-documents-get-get_financial_document.md) | `/documents/:doc_id` |
| [POST transition_financial_document](batch-030-routes/financial-documents-post-transition_financial_document.md) | `/documents/:doc_id/transition` |
| [GET financial_document_history](batch-030-routes/financial-documents-get-financial_document_history.md) | `/documents/:doc_id/history` |
| [POST post_plan](batch-030-routes/billing-post-post_plan.md) | `/plans` |
| [GET get_plans](batch-030-routes/billing-get-get_plans.md) | `/plans` |
| [POST post_subscribe](batch-030-routes/billing-post-post_subscribe.md) | `/subscribe` |
| [GET get_subscriptions](batch-030-routes/billing-get-get_subscriptions.md) | `/subscriptions/:company` |
| [POST post_upgrade](batch-030-routes/billing-post-post_upgrade.md) | `/upgrade` |
| [POST post_pos_sales_summary](batch-030-routes/pos-post-post_pos_sales_summary.md) | `/reports/sales-summary`, `/pos-integration/reports/sales-summary` |
| [GET get_pos_metrics](batch-030-routes/pos-get-get_pos_metrics.md) | `/pos-metrics`, `/pos-integration/metrics` |
| [GET get_pos_devices](batch-030-routes/pos-get-get_pos_devices.md) | `/pos-integration/devices` |
| [POST post_pos_device](batch-030-routes/pos-post-post_pos_device.md) | `/pos-integration/devices` |
| [GET get_pos_device](batch-030-routes/pos-get-get_pos_device.md) | `/pos-integration/devices/:id` |
| [PUT put_pos_device_status](batch-030-routes/pos-put-put_pos_device_status.md) | `/pos-integration/devices/:id/status` |
| [GET get_pos_takings](batch-030-routes/pos-get-get_pos_takings.md) | `/pos-integration/transactions` |
| [POST post_pos_taking](batch-030-routes/pos-post-post_pos_taking.md) | `/pos-integration/transactions` |
| [POST post_pos_batch](batch-030-routes/pos-post-post_pos_batch.md) | `/pos-integration/transactions/batch` |
| [GET get_pos_taking](batch-030-routes/pos-get-get_pos_taking.md) | `/pos-integration/transactions/:id` |
| [POST post_pos_taking_sync](batch-030-routes/pos-post-post_pos_taking_sync.md) | `/pos-integration/transactions/:id/sync` |
| [POST post_pos_inventory_sync](batch-030-routes/pos-post-post_pos_inventory_sync.md) | `/pos-integration/inventory/sync` |
| [POST post_pos_inventory_reconcile](batch-030-routes/pos-post-post_pos_inventory_reconcile.md) | `/pos-integration/inventory/reconcile` |
| [POST post_pos_webhook](batch-030-routes/pos-post-post_pos_webhook.md) | `/pos-integration/integrations/:pos_type/webhook` |
| [GET get_invoice_customers](batch-030-routes/invoicing-get-get_invoice_customers.md) | `/customers` |
| [POST post_invoice_customer](batch-030-routes/invoicing-post-post_invoice_customer.md) | `/customers` |
| [GET get_invoice_customer](batch-030-routes/invoicing-get-get_invoice_customer.md) | `/customers/:id` |
| [PUT put_invoice_customer](batch-030-routes/invoicing-put-put_invoice_customer.md) | `/customers/:id` |
| [DELETE delete_invoice_customer](batch-030-routes/invoicing-delete-delete_invoice_customer.md) | `/customers/:id` |
| [GET get_invoices](batch-030-routes/invoicing-get-get_invoices.md) | `/invoices` |
| [POST post_invoice](batch-030-routes/invoicing-post-post_invoice.md) | `/invoices` |
| [GET get_invoice_discounts](batch-030-routes/invoicing-get-get_invoice_discounts.md) | `/invoices/discounts` |
| [POST post_invoice_discount](batch-030-routes/invoicing-post-post_invoice_discount.md) | `/invoices/discounts` |
| [POST post_invoice_discount_quote](batch-030-routes/invoicing-post-post_invoice_discount_quote.md) | `/invoices/discounts/quote` |
| [GET get_invoice](batch-030-routes/invoicing-get-get_invoice.md) | `/invoices/:id` |
| [PUT put_invoice](batch-030-routes/invoicing-put-put_invoice.md) | `/invoices/:id` |
| [DELETE delete_invoice](batch-030-routes/invoicing-delete-delete_invoice.md) | `/invoices/:id` |
| [POST post_invoice_payment](batch-030-routes/invoicing-post-post_invoice_payment.md) | `/invoices/:id/record-payment` |
| [GET get_invoice_payments](batch-030-routes/invoicing-get-get_invoice_payments.md) | `/invoices/:id/payments` |
| [POST post_automation_template](batch-030-routes/reporting-post-post_automation_template.md) | `/templates`, `/report-automation/templates` |
| [GET list_automation_templates](batch-030-routes/reporting-get-list_automation_templates.md) | `/templates`, `/report-automation/templates` |
| [POST post_automation_schedule](batch-030-routes/reporting-post-post_automation_schedule.md) | `/schedules`, `/report-automation/schedules` |
| [GET list_automation_schedules](batch-030-routes/reporting-get-list_automation_schedules.md) | `/schedules`, `/report-automation/schedules` |
| [POST post_automation_schedule_run](batch-030-routes/reporting-post-post_automation_schedule_run.md) | `/schedules/:id/run`, `/report-automation/schedules/:schedule_id/run` |
| [PUT put_automation_schedule_pause](batch-030-routes/reporting-put-put_automation_schedule_pause.md) | `/schedules/:id/pause`, `/report-automation/schedules/:schedule_id/pause` |
| [PUT put_automation_schedule_resume](batch-030-routes/reporting-put-put_automation_schedule_resume.md) | `/schedules/:id/resume`, `/report-automation/schedules/:schedule_id/resume` |
| [GET get_generated_reports](batch-030-routes/reporting-get-get_generated_reports.md) | `/generated-reports`, `/report-automation/reports` |
| [POST post_distribution_list](batch-030-routes/reporting-post-post_distribution_list.md) | `/lists` |
| [GET list_distribution_lists](batch-030-routes/reporting-get-list_distribution_lists.md) | `/lists` |
| [POST post_distribution_subscription](batch-030-routes/reporting-post-post_distribution_subscription.md) | `/subscriptions` |
| [GET list_distribution_subscriptions](batch-030-routes/reporting-get-list_distribution_subscriptions.md) | `/subscriptions` |
| [POST post_distribution_send](batch-030-routes/reporting-post-post_distribution_send.md) | `/subscriptions/:id/distribute` |
| [GET list_distribution_logs](batch-030-routes/reporting-get-list_distribution_logs.md) | `/logs` |
| [POST post_report_generate](batch-030-routes/reporting-post-post_report_generate.md) | `/generate` |
| [POST post_report_schedule](batch-030-routes/reporting-post-post_report_schedule.md) | `/schedule` |
| [POST post_dashboard_load](batch-030-routes/reporting-post-post_dashboard_load.md) | `/load` |
| [POST post_dashboard_custom](batch-030-routes/reporting-post-post_dashboard_custom.md) | `/custom` |
| [POST post_creditor_transaction](batch-030-routes/payables-post-post_creditor_transaction.md) | `/creditor-transactions` |
| [GET get_purchases_control_summary](batch-030-routes/payables-get-get_purchases_control_summary.md) | `/purchases-control-account/summary` |
| [GET get_creditors](batch-030-routes/payables-get-get_creditors.md) | `/creditors` |
| [POST reconcile_purchases_control_account](batch-030-routes/payables-post-reconcile_purchases_control_account.md) | `/purchases-reconcile` |
| [POST post_expense](batch-030-routes/payables-post-post_expense.md) | `/expenses`, `/expense-tracking/expenses` |
| [GET get_expenses](batch-030-routes/payables-get-get_expenses.md) | `/expenses/:company_id`, `/expense-tracking/expenses/:company_id` |
| [PUT approve_expense](batch-030-routes/payables-put-approve_expense.md) | `/expenses/:expense_id/approve`, `/expense-tracking/expenses/:expense_id/approve` |
| [PUT reject_expense](batch-030-routes/payables-put-reject_expense.md) | `/expenses/:expense_id/reject`, `/expense-tracking/expenses/:expense_id/reject` |
| [GET get_expense_summary](batch-030-routes/payables-get-get_expense_summary.md) | `/expense-summary/:company_id`, `/expense-tracking/summary/:company_id` |
| [GET list_departments](batch-030-routes/departments-get-list_departments.md) | `/departmental-accounting/departments`, `/records/departmental-accounting/departments` |
| [POST create_department](batch-030-routes/departments-post-create_department.md) | `/departmental-accounting/departments`, `/records/departmental-accounting/departments` |
| [GET get_department](batch-030-routes/departments-get-get_department.md) | `/departmental-accounting/departments/:department_id`, `/records/departmental-accounting/departments/:department_id` |
| [PUT update_department](batch-030-routes/departments-put-update_department.md) | `/departmental-accounting/departments/:department_id`, `/records/departmental-accounting/departments/:department_id` |
| [GET department_hierarchy](batch-030-routes/departments-get-department_hierarchy.md) | `/departmental-accounting/departments/:department_id/hierarchy`, `/records/departmental-accounting/departments/:department_id/hierarchy` |
| [GET department_financials](batch-030-routes/departments-get-department_financials.md) | `/departmental-accounting/departments/:department_id/financials`, `/records/departmental-accounting/departments/:department_id/financials` |
| [GET performance_report](batch-030-routes/departments-get-performance_report.md) | `/departmental-accounting/departments/:department_id/performance-report`, `/records/departmental-accounting/departments/:department_id/performance-report` |
| [GET list_allocation_rules](batch-030-routes/departments-get-list_allocation_rules.md) | `/departmental-accounting/allocation-rules`, `/records/departmental-accounting/allocation-rules` |
| [POST create_allocation_rule](batch-030-routes/departments-post-create_allocation_rule.md) | `/departmental-accounting/allocation-rules`, `/records/departmental-accounting/allocation-rules` |
| [DELETE deactivate_allocation_rule](batch-030-routes/departments-delete-deactivate_allocation_rule.md) | `/departmental-accounting/allocation-rules/:rule_id`, `/records/departmental-accounting/allocation-rules/:rule_id` |
| [GET list_cost_pools](batch-030-routes/departments-get-list_cost_pools.md) | `/departmental-accounting/cost-pools`, `/records/departmental-accounting/cost-pools` |
| [POST create_cost_pool](batch-030-routes/departments-post-create_cost_pool.md) | `/departmental-accounting/cost-pools`, `/records/departmental-accounting/cost-pools` |
| [GET get_cost_pool](batch-030-routes/departments-get-get_cost_pool.md) | `/departmental-accounting/cost-pools/:pool_id`, `/records/departmental-accounting/cost-pools/:pool_id` |
| [POST run_allocation](batch-030-routes/departments-post-run_allocation.md) | `/departmental-accounting/allocate`, `/records/departmental-accounting/allocate` |
| [GET allocation_results](batch-030-routes/departments-get-allocation_results.md) | `/departmental-accounting/allocations/:pool_id`, `/records/departmental-accounting/allocations/:pool_id` |
| [GET list_inter_department_bills](batch-030-routes/departments-get-list_inter_department_bills.md) | `/departmental-accounting/inter-department-bills`, `/records/departmental-accounting/inter-department-bills` |
| [POST create_inter_department_bill](batch-030-routes/departments-post-create_inter_department_bill.md) | `/departmental-accounting/inter-department-bills`, `/records/departmental-accounting/inter-department-bills` |
| [POST approve_inter_department_bill](batch-030-routes/departments-post-approve_inter_department_bill.md) | `/departmental-accounting/inter-department-bills/:bill_id/approve`, `/records/departmental-accounting/inter-department-bills/:bill_id/approve` |
| [GET compare_departments](batch-030-routes/departments-get-compare_departments.md) | `/departmental-accounting/reports/department-comparison`, `/records/departmental-accounting/reports/department-comparison` |
| [POST compare_departments](batch-030-routes/departments-post-compare_departments.md) | `/departmental-accounting/reports/department-comparison`, `/records/departmental-accounting/reports/department-comparison` |
| [GET cost_distribution](batch-030-routes/departments-get-cost_distribution.md) | `/departmental-accounting/reports/cost-distribution`, `/records/departmental-accounting/reports/cost-distribution` |
| [GET list_companies](batch-030-routes/company-get-list_companies.md) | `/company-accounting/companies`, `/records/company-accounting/companies` |
| [POST create_company](batch-030-routes/company-post-create_company.md) | `/company-accounting/companies`, `/records/company-accounting/companies` |
| [GET get_company](batch-030-routes/company-get-get_company.md) | `/company-accounting/companies/:company_id`, `/records/company-accounting/companies/:company_id` |
| [PUT update_company](batch-030-routes/company-put-update_company.md) | `/company-accounting/companies/:company_id`, `/records/company-accounting/companies/:company_id` |
| [GET list_company_shareholders](batch-030-routes/company-get-list_company_shareholders.md) | `/company-accounting/shareholders`, `/records/company-accounting/shareholders` |
| [POST register_company_shareholder](batch-030-routes/company-post-register_company_shareholder.md) | `/company-accounting/shareholders`, `/records/company-accounting/shareholders` |
| [GET list_share_capital](batch-030-routes/company-get-list_share_capital.md) | `/company-accounting/share-capital`, `/records/company-accounting/share-capital` |
| [POST create_share_capital](batch-030-routes/company-post-create_share_capital.md) | `/company-accounting/share-capital`, `/records/company-accounting/share-capital` |
| [GET list_capital_transactions](batch-030-routes/company-get-list_capital_transactions.md) | `/company-accounting/capital-transactions`, `/records/company-accounting/capital-transactions` |
| [POST record_capital_transaction](batch-030-routes/company-post-record_capital_transaction.md) | `/company-accounting/capital-transactions`, `/records/company-accounting/capital-transactions` |
| [GET list_dividends](batch-030-routes/company-get-list_dividends.md) | `/company-accounting/dividends`, `/records/company-accounting/dividends` |
| [POST declare_dividend](batch-030-routes/company-post-declare_dividend.md) | `/company-accounting/dividends`, `/records/company-accounting/dividends` |
| [POST pay_dividend](batch-030-routes/company-post-pay_dividend.md) | `/company-accounting/dividends/:dividend_id/pay` |
| [PUT pay_dividend](batch-030-routes/company-put-pay_dividend.md) | `/company-accounting/dividends/:dividend_id/pay`, `/records/company-accounting/dividends/:dividend_id/pay` |
| [GET dividend_payments](batch-030-routes/company-get-dividend_payments.md) | `/company-accounting/dividends/:dividend_id/payments`, `/records/company-accounting/dividends/:dividend_id/payments` |
| [GET retained_earnings](batch-030-routes/company-get-retained_earnings.md) | `/company-accounting/retained-earnings`, `/records/company-accounting/retained-earnings` |
| [POST record_retained_earnings](batch-030-routes/company-post-record_retained_earnings.md) | `/company-accounting/retained-earnings`, `/records/company-accounting/retained-earnings` |
| [GET company_reserves](batch-030-routes/company-get-company_reserves.md) | `/company-accounting/reserves`, `/records/company-accounting/reserves` |
| [POST create_company_reserve](batch-030-routes/company-post-create_company_reserve.md) | `/company-accounting/reserves`, `/records/company-accounting/reserves` |
| [GET equity_statement](batch-030-routes/company-get-equity_statement.md) | `/company-accounting/reports/equity-statement/:company_id`, `/records/company-accounting/reports/equity-statement/:company_id` |
| [GET shareholder_register](batch-030-routes/company-get-shareholder_register.md) | `/company-accounting/reports/shareholder-register/:company_id`, `/records/company-accounting/reports/shareholder-register/:company_id` |
| [GET dividend_history](batch-030-routes/company-get-dividend_history.md) | `/company-accounting/reports/dividend-history/:company_id`, `/records/company-accounting/reports/dividend-history/:company_id` |
| [POST generate_statement_trading_account](batch-030-routes/costing-post-generate_statement_trading_account.md) | `/absorption-costing-statement/trading-account/generate` |
| [GET statement_trading_accounts](batch-030-routes/costing-get-statement_trading_accounts.md) | `/absorption-costing-statement/trading-account` |
| [GET one_statement_trading_account](batch-030-routes/costing-get-one_statement_trading_account.md) | `/absorption-costing-statement/trading-account/:statement_id` |
| [POST add_statement_expenses](batch-030-routes/costing-post-add_statement_expenses.md) | `/absorption-costing-statement/trading-account/:statement_id/add-expenses` |
| [POST generate_production_cost_statement](batch-030-routes/costing-post-generate_production_cost_statement.md) | `/absorption-costing-statement/production-cost/generate` |
| [GET statement_production_costs](batch-030-routes/costing-get-statement_production_costs.md) | `/absorption-costing-statement/production-cost` |
| [POST overhead_rate](batch-030-routes/costing-post-overhead_rate.md) | `/overhead-absorption-rate/calculate` |
| [POST overhead_base_rate (0)](batch-030-routes/costing-post-overhead_base_rate-0.md) | `/overhead-absorption-rate/machine-hours-rate` |
| [POST overhead_base_rate (1)](batch-030-routes/costing-post-overhead_base_rate-1.md) | `/overhead-absorption-rate/labour-hours-rate` |
| [POST overhead_base_rate (2)](batch-030-routes/costing-post-overhead_base_rate-2.md) | `/overhead-absorption-rate/labour-cost-rate` |
| [POST overhead_base_rate (3)](batch-030-routes/costing-post-overhead_base_rate-3.md) | `/overhead-absorption-rate/material-cost-rate` |
| [POST overhead_base_rate (4)](batch-030-routes/costing-post-overhead_base_rate-4.md) | `/overhead-absorption-rate/prime-cost-rate` |
| [POST overhead_base_rate (5)](batch-030-routes/costing-post-overhead_base_rate-5.md) | `/overhead-absorption-rate/unit-rate` |
| [POST overhead_blanket_rate](batch-030-routes/costing-post-overhead_blanket_rate.md) | `/overhead-absorption-rate/blanket-rate` |
| [POST overhead_absorbed](batch-030-routes/costing-post-overhead_absorbed.md) | `/overhead-absorption-rate/absorbed-overhead` |
| [GET overhead_rates](batch-030-routes/costing-get-overhead_rates.md) | `/overhead-absorption-rate/rates` |
| [GET overhead_analyses](batch-030-routes/costing-get-overhead_analyses.md) | `/overhead-absorption-rate/analyses` |
| [POST apportionment_rule](batch-030-routes/costing-post-apportionment_rule.md) | `/basis-apportionment/rules/create` |
| [GET apportionment_rules](batch-030-routes/costing-get-apportionment_rules.md) | `/basis-apportionment/rules` |
| [POST apportionment_by_basis (0)](batch-030-routes/costing-post-apportionment_by_basis-0.md) | `/basis-apportionment/apportion/floor-area` |
| [POST apportionment_by_basis (1)](batch-030-routes/costing-post-apportionment_by_basis-1.md) | `/basis-apportionment/apportion/volume` |
| [POST apportionment_by_basis (2)](batch-030-routes/costing-post-apportionment_by_basis-2.md) | `/basis-apportionment/apportion/cost` |
| [POST apportionment_by_basis (3)](batch-030-routes/costing-post-apportionment_by_basis-3.md) | `/basis-apportionment/apportion/net-book-value` |
| [POST apportionment_by_basis (4)](batch-030-routes/costing-post-apportionment_by_basis-4.md) | `/basis-apportionment/apportion/replacement-value` |
| [POST apportionment_by_basis (5)](batch-030-routes/costing-post-apportionment_by_basis-5.md) | `/basis-apportionment/apportion/personnel` |
| [POST apportionment_by_basis (6)](batch-030-routes/costing-post-apportionment_by_basis-6.md) | `/basis-apportionment/apportion/requisitions` |
| [GET apportionment_results](batch-030-routes/costing-get-apportionment_results.md) | `/basis-apportionment/results` |
