# Batch 031: service and alias compatibility contracts

323 groups by shared declared handler, HTTP method and selector; 555 unique literal method/path registrations in five selected families. Shared handler is not proof of equal runtime behavior. Test status: NotRun.

| Contract | Registered addresses |
|---|---|
| [GET book_budgets](batch-031-routes/budget-get-book_budgets.md) | `/records/budget-register/budgets` |
| [POST keep_budget](batch-031-routes/budget-post-keep_budget.md) | `/records/budget-register/budgets` |
| [GET one_budget](batch-031-routes/budget-get-one_budget.md) | `/records/budget-register/budgets/:budget_id` |
| [DELETE remove_budget](batch-031-routes/budget-delete-remove_budget.md) | `/records/budget-register/budgets/:budget_id` |
| [GET plan_variance](batch-031-routes/budget-get-plan_variance.md) | `/records/budget-register/budgets/:budget_id/variance` |
| [POST record_share_premium](batch-031-routes/equity-post-record_share_premium.md) | `/records/share-premium/entries/record`, `/share-premium/entries/record` |
| [GET share_premium_entries](batch-031-routes/equity-get-share_premium_entries.md) | `/records/share-premium/entries`, `/share-premium/entries` |
| [POST utilize_share_premium](batch-031-routes/equity-post-utilize_share_premium.md) | `/records/share-premium/utilizations/record`, `/share-premium/utilizations/record` |
| [GET share_premium_utilizations](batch-031-routes/equity-get-share_premium_utilizations.md) | `/records/share-premium/utilizations`, `/share-premium/utilizations` |
| [POST adjust_share_premium](batch-031-routes/equity-post-adjust_share_premium.md) | `/records/share-premium/adjustments/create`, `/share-premium/adjustments/create` |
| [GET share_premium_summary](batch-031-routes/equity-get-share_premium_summary.md) | `/records/share-premium/summary/:company_id`, `/share-premium/summary/:company_id` |
| [POST record_redemption](batch-031-routes/equity-post-record_redemption.md) | `/records/capital-redemption-reserve/redemptions/record`, `/capital-redemption-reserve/redemptions/record` |
| [GET list_redemptions](batch-031-routes/equity-get-list_redemptions.md) | `/records/capital-redemption-reserve/redemptions`, `/capital-redemption-reserve/redemptions` |
| [POST create_crr](batch-031-routes/equity-post-create_crr.md) | `/records/capital-redemption-reserve/creations/create`, `/capital-redemption-reserve/creations/create` |
| [GET list_crr_creations](batch-031-routes/equity-get-list_crr_creations.md) | `/records/capital-redemption-reserve/creations`, `/capital-redemption-reserve/creations` |
| [POST utilize_crr](batch-031-routes/equity-post-utilize_crr.md) | `/records/capital-redemption-reserve/utilizations/record`, `/capital-redemption-reserve/utilizations/record` |
| [GET list_crr_utilizations](batch-031-routes/equity-get-list_crr_utilizations.md) | `/records/capital-redemption-reserve/utilizations`, `/capital-redemption-reserve/utilizations` |
| [GET crr_summary](batch-031-routes/equity-get-crr_summary.md) | `/records/capital-redemption-reserve/summary/:company_id`, `/capital-redemption-reserve/summary/:company_id` |
| [GET reserves](batch-031-routes/equity-get-reserves.md) | `/records/general-reserve/reserves`, `/general-reserve/reserves` |
| [POST create_reserve](batch-031-routes/equity-post-create_reserve.md) | `/records/general-reserve/reserves`, `/general-reserve/reserves`, `/general-reserve/reserves/create` |
| [GET one_reserve](batch-031-routes/equity-get-one_reserve.md) | `/records/general-reserve/reserves/:reserve_id`, `/general-reserve/reserves/:reserve_id` |
| [POST allocate_reserve](batch-031-routes/equity-post-allocate_reserve.md) | `/records/general-reserve/reserves/:reserve_id/allocate`, `/general-reserve/reserves/:reserve_id/allocate` |
| [POST utilize_reserve](batch-031-routes/equity-post-utilize_reserve.md) | `/records/general-reserve/reserves/:reserve_id/utilize`, `/general-reserve/reserves/:reserve_id/utilize` |
| [GET reserve_history](batch-031-routes/equity-get-reserve_history.md) | `/records/general-reserve/reserves/:reserve_id/history`, `/general-reserve/reserves/:reserve_id/history` |
| [GET profit_appropriations](batch-031-routes/equity-get-profit_appropriations.md) | `/records/retained-profits/appropriations`, `/retained-profits/appropriations` |
| [POST create_profit_appropriation](batch-031-routes/equity-post-create_profit_appropriation.md) | `/records/retained-profits/appropriations`, `/retained-profits/appropriations`, `/retained-profits/appropriations/create` |
| [GET interim_dividends](batch-031-routes/equity-get-interim_dividends.md) | `/records/retained-profits/interim-dividends`, `/retained-profits/interim-dividends` |
| [POST declare_interim_dividend](batch-031-routes/equity-post-declare_interim_dividend.md) | `/records/retained-profits/interim-dividends`, `/retained-profits/interim-dividends`, `/retained-profits/interim-dividends/declare` |
| [POST pay_interim_dividend](batch-031-routes/equity-post-pay_interim_dividend.md) | `/records/retained-profits/interim-dividends/:dividend_id/pay`, `/retained-profits/interim-dividends/:dividend_id/pay` |
| [GET prior_year_adjustments](batch-031-routes/equity-get-prior_year_adjustments.md) | `/records/retained-profits/adjustments`, `/retained-profits/adjustments` |
| [POST create_prior_year_adjustment](batch-031-routes/equity-post-create_prior_year_adjustment.md) | `/records/retained-profits/adjustments`, `/retained-profits/adjustments`, `/retained-profits/adjustments/create` |
| [GET retained_earnings_summary](batch-031-routes/equity-get-retained_earnings_summary.md) | `/records/retained-profits/summary/:company_id`, `/retained-profits/summary/:company_id` |
| [POST issue_bonus_shares](batch-031-routes/equity-post-issue_bonus_shares.md) | `/records/bonus-shares/issue`, `/bonus-shares/issue` |
| [GET bonus_issues](batch-031-routes/equity-get-bonus_issues.md) | `/records/bonus-shares/issues`, `/bonus-shares/issues` |
| [GET ordinary_dividends](batch-031-routes/equity-get-ordinary_dividends.md) | `/records/ordinary-shares/dividends`, `/ordinary-shares/dividends` |
| [POST declare_ordinary_dividend](batch-031-routes/equity-post-declare_ordinary_dividend.md) | `/records/ordinary-shares/dividends`, `/ordinary-shares/dividends/declare`, `/ordinary-shares/dividends` |
| [POST pay_ordinary_dividend](batch-031-routes/equity-post-pay_ordinary_dividend.md) | `/records/ordinary-shares/dividends/:dividend_id/pay`, `/ordinary-shares/dividends/:dividend_id/pay` |
| [GET preference_classes](batch-031-routes/equity-get-preference_classes.md) | `/records/preference-shares/classes`, `/preference-shares/classes` |
| [POST create_preference_class](batch-031-routes/equity-post-create_preference_class.md) | `/records/preference-shares/classes`, `/preference-shares/classes/create`, `/preference-shares/classes` |
| [POST issue_preference_shares](batch-031-routes/equity-post-issue_preference_shares.md) | `/records/preference-shares/classes/:class_id/issue`, `/preference-shares/classes/:class_id/issue` |
| [POST declare_preference_dividend](batch-031-routes/equity-post-declare_preference_dividend.md) | `/records/preference-shares/classes/:class_id/dividends`, `/preference-shares/classes/:class_id/dividends/declare` |
| [POST pay_preference_dividend](batch-031-routes/equity-post-pay_preference_dividend.md) | `/records/preference-shares/dividends/:dividend_id/pay`, `/preference-shares/classes/:class_id/dividends/:dividend_id/pay` |
| [POST redeem_preference_shares](batch-031-routes/equity-post-redeem_preference_shares.md) | `/records/preference-shares/classes/:class_id/redeem`, `/preference-shares/classes/:class_id/redeem` |
| [GET preference_dividends](batch-031-routes/equity-get-preference_dividends.md) | `/records/preference-shares/dividends`, `/preference-shares/dividends` |
| [GET share_classes](batch-031-routes/equity-get-share_classes.md) | `/records/authorized-share-capital/share-classes`, `/authorized-share-capital/share-classes` |
| [POST create_share_class](batch-031-routes/equity-post-create_share_class.md) | `/records/authorized-share-capital/share-classes`, `/authorized-share-capital/share-classes` |
| [GET one_share_class](batch-031-routes/equity-get-one_share_class.md) | `/records/authorized-share-capital/share-classes/:class_id`, `/authorized-share-capital/share-classes/:class_id` |
| [POST issue_class_shares](batch-031-routes/equity-post-issue_class_shares.md) | `/records/authorized-share-capital/share-classes/:class_id/issue`, `/authorized-share-capital/share-classes/:class_id/issue` |
| [GET class_issuances](batch-031-routes/equity-get-class_issuances.md) | `/records/authorized-share-capital/share-classes/:class_id/issuances`, `/authorized-share-capital/share-classes/:class_id/issuances` |
| [POST buyback_class_shares](batch-031-routes/equity-post-buyback_class_shares.md) | `/records/authorized-share-capital/share-classes/:class_id/buyback`, `/authorized-share-capital/share-classes/:class_id/buyback` |
| [GET share_capital_summary](batch-031-routes/equity-get-share_capital_summary.md) | `/records/authorized-share-capital/summary`, `/authorized-share-capital/summary` |
| [POST record_asset_revaluation](batch-031-routes/equity-post-record_asset_revaluation.md) | `/records/revaluation-reserve/revaluations/record`, `/revaluation-reserve/revaluations/record` |
| [POST record_reserve_utilization](batch-031-routes/equity-post-record_reserve_utilization.md) | `/records/revaluation-reserve/utilizations/record`, `/revaluation-reserve/utilizations/record` |
| [GET revaluations](batch-031-routes/equity-get-revaluations.md) | `/records/revaluation-reserve/revaluations`, `/revaluation-reserve/revaluations` |
| [GET cumulative_revaluation](batch-031-routes/equity-get-cumulative_revaluation.md) | `/records/revaluation-reserve/cumulative/:asset_id`, `/revaluation-reserve/cumulative/:asset_id` |
| [GET revaluation_summary](batch-031-routes/equity-get-revaluation_summary.md) | `/records/revaluation-reserve/summary/:company_id`, `/revaluation-reserve/summary/:company_id` |
| [POST analyze_treasury](batch-031-routes/treasury-post-analyze_treasury.md) | `/records/treasury-analytics/analyze`, `/treasury-analytics/analyze` |
| [GET treasury_kpi](batch-031-routes/treasury-get-treasury_kpi.md) | `/records/treasury-analytics/kpi/:company_id`, `/treasury-analytics/kpi/:company_id` |
| [POST record_equity_transaction](batch-031-routes/equity-post-record_equity_transaction.md) | `/records/equity-changes/transactions`, `/equity-changes/transactions` |
| [GET company_equity_transactions](batch-031-routes/equity-get-company_equity_transactions.md) | `/records/equity-changes/transactions/:company_id`, `/equity-changes/transactions/:company_id` |
| [POST generate_equity_statement](batch-031-routes/equity-post-generate_equity_statement.md) | `/records/equity-changes/statement`, `/equity-changes/statement` |
| [GET company_equity_statements](batch-031-routes/equity-get-company_equity_statements.md) | `/records/equity-changes/statements/:company_id`, `/equity-changes/statements/:company_id` |
| [GET risk_exposures](batch-031-routes/treasury-get-risk_exposures.md) | `/treasury-risk/exposures`, `/records/treasury-risk/exposures` |
| [POST open_risk_exposure](batch-031-routes/treasury-post-open_risk_exposure.md) | `/treasury-risk/exposures`, `/records/treasury-risk/exposures` |
| [GET risk_var_results](batch-031-routes/treasury-get-risk_var_results.md) | `/treasury-risk/var`, `/records/treasury-risk/var` |
| [POST calculate_risk_var](batch-031-routes/treasury-post-calculate_risk_var.md) | `/treasury-risk/var`, `/records/treasury-risk/var` |
| [GET stress_scenarios](batch-031-routes/treasury-get-stress_scenarios.md) | `/treasury-risk/scenarios`, `/records/treasury-risk/scenarios` |
| [POST open_stress_scenario](batch-031-routes/treasury-post-open_stress_scenario.md) | `/treasury-risk/scenarios`, `/records/treasury-risk/scenarios` |
| [POST run_stress](batch-031-routes/treasury-post-run_stress.md) | `/treasury-risk/scenarios/:scenario_id/run`, `/records/treasury-risk/scenarios/:scenario_id/run` |
| [GET stress_results](batch-031-routes/treasury-get-stress_results.md) | `/treasury-risk/stress-results`, `/records/treasury-risk/stress-results` |
| [GET risk_dashboard](batch-031-routes/treasury-get-risk_dashboard.md) | `/treasury-risk/dashboard`, `/records/treasury-risk/dashboard` |
| [GET treasury_policies](batch-031-routes/treasury-get-treasury_policies.md) | `/treasury-policy/policies`, `/records/treasury-policy/policies` |
| [POST open_treasury_policy](batch-031-routes/treasury-post-open_treasury_policy.md) | `/treasury-policy/policies`, `/records/treasury-policy/policies` |
| [GET policy_limits](batch-031-routes/treasury-get-policy_limits.md) | `/treasury-policy/policies/:policy_id/limits`, `/records/treasury-policy/policies/:policy_id/limits` |
| [POST set_policy_limit](batch-031-routes/treasury-post-set_policy_limit.md) | `/treasury-policy/policies/:policy_id/limits`, `/records/treasury-policy/policies/:policy_id/limits` |
| [POST check_policy_limit](batch-031-routes/treasury-post-check_policy_limit.md) | `/treasury-policy/limits/:limit_id/check`, `/records/treasury-policy/limits/:limit_id/check` |
| [GET policy_compliance_checks](batch-031-routes/treasury-get-policy_compliance_checks.md) | `/treasury-policy/compliance`, `/records/treasury-policy/compliance` |
| [GET company_debt_loans](batch-031-routes/treasury-get-company_debt_loans.md) | `/debt-management/loans`, `/records/debt-management/loans` |
| [POST open_debt_loan](batch-031-routes/treasury-post-open_debt_loan.md) | `/debt-management/loans`, `/records/debt-management/loans` |
| [POST debt_loan_schedule](batch-031-routes/treasury-post-debt_loan_schedule.md) | `/debt-management/loans/:loan_id/schedule`, `/records/debt-management/loans/:loan_id/schedule` |
| [GET company_debt_summary](batch-031-routes/treasury-get-company_debt_summary.md) | `/debt-management/summary`, `/records/debt-management/summary` |
| [GET company_compliance_checks](batch-031-routes/treasury-get-company_compliance_checks.md) | `/treasury-compliance/checks/:company_id`, `/records/treasury-compliance/checks/:company_id` |
| [PUT set_compliance_verdict](batch-031-routes/treasury-put-set_compliance_verdict.md) | `/treasury-compliance/checks/:check_id/status`, `/records/treasury-compliance/checks/:check_id/status` |
| [GET company_compliance_report](batch-031-routes/treasury-get-company_compliance_report.md) | `/treasury-compliance/report/:company_id`, `/records/treasury-compliance/report/:company_id` |
| [POST open_sovereign_account](batch-031-routes/treasury-post-open_sovereign_account.md) | `/sovereign-treasury/accounts`, `/records/sovereign-treasury/accounts` |
| [GET sovereign_accounts](batch-031-routes/treasury-get-sovereign_accounts.md) | `/sovereign-treasury/accounts/:country`, `/records/sovereign-treasury/accounts/:country` |
| [POST register_sovereign_debt](batch-031-routes/treasury-post-register_sovereign_debt.md) | `/sovereign-treasury/debt`, `/records/sovereign-treasury/debt` |
| [GET sovereign_debts](batch-031-routes/treasury-get-sovereign_debts.md) | `/sovereign-treasury/debt/:country`, `/records/sovereign-treasury/debt/:country` |
| [POST set_sovereign_fiscal_position](batch-031-routes/treasury-post-set_sovereign_fiscal_position.md) | `/sovereign-treasury/fiscal-position`, `/records/sovereign-treasury/fiscal-position` |
| [GET sovereign_fiscal_position](batch-031-routes/treasury-get-sovereign_fiscal_position.md) | `/sovereign-treasury/fiscal-position/:country`, `/records/sovereign-treasury/fiscal-position/:country` |
| [POST generate_cash_position_report](batch-031-routes/treasury-post-generate_cash_position_report.md) | `/treasury-reporting/reports/cash-position`, `/records/treasury-reporting/reports/cash-position` |
| [POST generate_fx_exposure_report](batch-031-routes/treasury-post-generate_fx_exposure_report.md) | `/treasury-reporting/reports/fx-exposure`, `/records/treasury-reporting/reports/fx-exposure` |
| [POST generate_debt_portfolio_report](batch-031-routes/treasury-post-generate_debt_portfolio_report.md) | `/treasury-reporting/reports/debt-portfolio`, `/records/treasury-reporting/reports/debt-portfolio` |
| [GET treasury_reports](batch-031-routes/treasury-get-treasury_reports.md) | `/treasury-reporting/reports`, `/records/treasury-reporting/reports` |
| [GET one_treasury_report](batch-031-routes/treasury-get-one_treasury_report.md) | `/treasury-reporting/reports/:report_id`, `/records/treasury-reporting/reports/:report_id` |
| [POST record_treasury_flow](batch-031-routes/treasury-post-record_treasury_flow.md) | `/treasury-management/cashflows`, `/records/treasury-management/cashflows` |
| [GET company_treasury_flows](batch-031-routes/treasury-get-company_treasury_flows.md) | `/treasury-management/cashflows/:company_id`, `/records/treasury-management/cashflows/:company_id` |
| [GET company_cash_position](batch-031-routes/treasury-get-company_cash_position.md) | `/treasury-management/position/:company_id`, `/records/treasury-management/position/:company_id` |
| [PUT set_company_cash_position](batch-031-routes/treasury-put-set_company_cash_position.md) | `/treasury-management/position/:company_id`, `/records/treasury-management/position/:company_id` |
| [POST company_cash_forecast](batch-031-routes/treasury-post-company_cash_forecast.md) | `/treasury-management/forecast/:company_id`, `/records/treasury-management/forecast/:company_id` |
| [GET treasury_investment_options](batch-031-routes/treasury-get-treasury_investment_options.md) | `/treasury-management/investment-options`, `/records/treasury-management/investment-options` |
| [GET cash_accounts](batch-031-routes/treasury-get-cash_accounts.md) | `/cash-management/accounts`, `/records/cash-management/accounts` |
| [POST open_cash_account](batch-031-routes/treasury-post-open_cash_account.md) | `/cash-management/accounts`, `/records/cash-management/accounts` |
| [GET cash_transfers](batch-031-routes/treasury-get-cash_transfers.md) | `/cash-management/transfers`, `/records/cash-management/transfers` |
| [POST move_cash](batch-031-routes/treasury-post-move_cash.md) | `/cash-management/transfers`, `/records/cash-management/transfers` |
| [GET liquidity_history](batch-031-routes/treasury-get-liquidity_history.md) | `/cash-management/liquidity`, `/records/cash-management/liquidity` |
| [POST measure_liquidity](batch-031-routes/treasury-post-measure_liquidity.md) | `/cash-management/liquidity`, `/records/cash-management/liquidity` |
| [GET fx_rates](batch-031-routes/treasury-get-fx_rates.md) | `/foreign-exchange/rates`, `/records/foreign-exchange/rates` |
| [GET fx_rate](batch-031-routes/treasury-get-fx_rate.md) | `/foreign-exchange/rates/:currency`, `/records/foreign-exchange/rates/:currency` |
| [POST fx_convert](batch-031-routes/treasury-post-fx_convert.md) | `/foreign-exchange/convert`, `/records/foreign-exchange/convert` |
| [POST fx_hedge](batch-031-routes/treasury-post-fx_hedge.md) | `/foreign-exchange/hedge`, `/records/foreign-exchange/hedge` |
| [GET petty_cash_funds](batch-031-routes/treasury-get-petty_cash_funds.md) | `/petty-cash/funds`, `/records/petty-cash/funds` |
| [POST open_petty_cash_fund](batch-031-routes/treasury-post-open_petty_cash_fund.md) | `/petty-cash/funds`, `/records/petty-cash/funds` |
| [GET petty_cash_fund](batch-031-routes/treasury-get-petty_cash_fund.md) | `/petty-cash/funds/:fund_id`, `/records/petty-cash/funds/:fund_id` |
| [PUT change_petty_cash_fund](batch-031-routes/treasury-put-change_petty_cash_fund.md) | `/petty-cash/funds/:fund_id`, `/records/petty-cash/funds/:fund_id` |
| [POST close_petty_cash_fund](batch-031-routes/treasury-post-close_petty_cash_fund.md) | `/petty-cash/funds/:fund_id/close`, `/records/petty-cash/funds/:fund_id/close` |
| [GET petty_cash_fund_balance](batch-031-routes/treasury-get-petty_cash_fund_balance.md) | `/petty-cash/funds/:fund_id/balance`, `/records/petty-cash/funds/:fund_id/balance` |
| [GET petty_cash_fund_summary](batch-031-routes/treasury-get-petty_cash_fund_summary.md) | `/petty-cash/funds/:fund_id/summary`, `/records/petty-cash/funds/:fund_id/summary` |
| [GET petty_cash_transactions](batch-031-routes/treasury-get-petty_cash_transactions.md) | `/petty-cash/transactions`, `/records/petty-cash/transactions` |
| [POST add_petty_cash_transaction](batch-031-routes/treasury-post-add_petty_cash_transaction.md) | `/petty-cash/transactions`, `/records/petty-cash/transactions` |
| [GET petty_cash_transaction](batch-031-routes/treasury-get-petty_cash_transaction.md) | `/petty-cash/transactions/:transaction_id`, `/records/petty-cash/transactions/:transaction_id` |
| [GET petty_cash_vouchers](batch-031-routes/treasury-get-petty_cash_vouchers.md) | `/petty-cash/vouchers`, `/records/petty-cash/vouchers` |
| [POST add_petty_cash_voucher](batch-031-routes/treasury-post-add_petty_cash_voucher.md) | `/petty-cash/vouchers`, `/records/petty-cash/vouchers` |
| [PUT approve_petty_cash_voucher](batch-031-routes/treasury-put-approve_petty_cash_voucher.md) | `/petty-cash/vouchers/:voucher_id/approve`, `/records/petty-cash/vouchers/:voucher_id/approve` |
| [GET list_replenishment_requests](batch-031-routes/treasury-get-list_replenishment_requests.md) | `/petty-cash/replenishments`, `/records/petty-cash/replenishments` |
| [POST add_replenishment](batch-031-routes/treasury-post-add_replenishment.md) | `/petty-cash/replenishments`, `/records/petty-cash/replenishments` |
| [PUT approve_replenishment_request](batch-031-routes/treasury-put-approve_replenishment_request.md) | `/petty-cash/replenishments/:replenishment_id/approve`, `/records/petty-cash/replenishments/:replenishment_id/approve` |
| [GET petty_cash_fund_report](batch-031-routes/treasury-get-petty_cash_fund_report.md) | `/petty-cash/reports/fund-report/:fund_id`, `/records/petty-cash/reports/fund-report/:fund_id` |
| [GET petty_cash_position](batch-031-routes/treasury-get-petty_cash_position.md) | `/petty-cash/reports/cash-position`, `/records/petty-cash/reports/cash-position` |
| [GET petty_cash_category_summary](batch-031-routes/treasury-get-petty_cash_category_summary.md) | `/petty-cash/reports/category-summary`, `/records/petty-cash/reports/category-summary` |
| [GET portfolios](batch-031-routes/finance-get-portfolios.md) | `/investment-monitoring/portfolios`, `/records/investment-monitoring/portfolios` |
| [POST open_portfolio](batch-031-routes/finance-post-open_portfolio.md) | `/investment-monitoring/portfolios`, `/records/investment-monitoring/portfolios` |
| [GET portfolio_holdings](batch-031-routes/finance-get-portfolio_holdings.md) | `/investment-monitoring/portfolios/:portfolio_id/holdings`, `/records/investment-monitoring/portfolios/:portfolio_id/holdings` |
| [POST add_portfolio_holding](batch-031-routes/finance-post-add_portfolio_holding.md) | `/investment-monitoring/portfolios/:portfolio_id/holdings`, `/records/investment-monitoring/portfolios/:portfolio_id/holdings` |
| [GET portfolio_performance](batch-031-routes/finance-get-portfolio_performance.md) | `/investment-monitoring/portfolios/:portfolio_id/performance`, `/records/investment-monitoring/portfolios/:portfolio_id/performance` |
| [POST measure_portfolio](batch-031-routes/finance-post-measure_portfolio.md) | `/investment-monitoring/portfolios/:portfolio_id/performance`, `/records/investment-monitoring/portfolios/:portfolio_id/performance` |
| [POST reprice_holding](batch-031-routes/finance-post-reprice_holding.md) | `/investment-monitoring/holdings/:holding_id/update-price`, `/records/investment-monitoring/holdings/:holding_id/update-price` |
| [GET trade_instruments](batch-031-routes/finance-get-trade_instruments.md) | `/trade-finance/instruments`, `/records/trade-finance/instruments` |
| [POST open_trade_instrument](batch-031-routes/finance-post-open_trade_instrument.md) | `/trade-finance/instruments`, `/records/trade-finance/instruments` |
| [POST present_trade_documents](batch-031-routes/finance-post-present_trade_documents.md) | `/trade-finance/instruments/:instrument_id/present`, `/records/trade-finance/instruments/:instrument_id/present` |
| [POST settle_trade_instrument](batch-031-routes/finance-post-settle_trade_instrument.md) | `/trade-finance/instruments/:instrument_id/settle`, `/records/trade-finance/instruments/:instrument_id/settle` |
| [POST budget_prepare](batch-031-routes/budget-post-budget_prepare.md) | `/budgeting/prepare`, `/records/budgeting/prepare` |
| [POST budget_create](batch-031-routes/budget-post-budget_create.md) | `/budgeting/budget`, `/records/budgeting/budget` |
| [POST budget_monitor](batch-031-routes/budget-post-budget_monitor.md) | `/budgeting/monitor`, `/records/budgeting/monitor` |
| [POST budget_analyze](batch-031-routes/budget-post-budget_analyze.md) | `/budgeting/analyze`, `/records/budgeting/analyze` |
| [POST budget_variance](batch-031-routes/budget-post-budget_variance.md) | `/budgeting/variance-analysis`, `/records/budgeting/variance-analysis` |
| [POST budget_forecast](batch-031-routes/budget-post-budget_forecast.md) | `/budgeting/forecast`, `/records/budgeting/forecast` |
| [POST budget_rolling_forecast](batch-031-routes/budget-post-budget_rolling_forecast.md) | `/budgeting/rolling-forecast`, `/records/budgeting/rolling-forecast` |
| [POST open_budget_package](batch-031-routes/budget-post-open_budget_package.md) | `/zero-based-budgeting/packages`, `/records/zero-based-budgeting/packages` |
| [GET budget_packages](batch-031-routes/budget-get-budget_packages.md) | `/zero-based-budgeting/packages/:company_id`, `/records/zero-based-budgeting/packages/:company_id` |
| [POST add_budget_item](batch-031-routes/budget-post-add_budget_item.md) | `/zero-based-budgeting/packages/:package_id/items`, `/records/zero-based-budgeting/packages/:package_id/items` |
| [PUT budget_package_status](batch-031-routes/budget-put-budget_package_status.md) | `/zero-based-budgeting/packages/:package_id/status`, `/records/zero-based-budgeting/packages/:package_id/status` |
| [PUT budget_item_priority](batch-031-routes/budget-put-budget_item_priority.md) | `/zero-based-budgeting/items/:item_id/priority`, `/records/zero-based-budgeting/items/:item_id/priority` |
| [GET budget_summary](batch-031-routes/budget-get-budget_summary.md) | `/zero-based-budgeting/summary/:company_id`, `/records/zero-based-budgeting/summary/:company_id` |
| [POST npv_calculate](batch-031-routes/finance-post-npv_calculate.md) | `/net-present-value/calculate`, `/records/net-present-value/calculate` |
| [POST npv_calculate_percent](batch-031-routes/finance-post-npv_calculate_percent.md) | `/net-present-value/calculate-percent`, `/records/net-present-value/calculate-percent` |
| [POST npv_compare](batch-031-routes/finance-post-npv_compare.md) | `/net-present-value/compare`, `/records/net-present-value/compare` |
| [POST npv_profitability_index](batch-031-routes/finance-post-npv_profitability_index.md) | `/net-present-value/profitability-index`, `/records/net-present-value/profitability-index` |
| [POST payback_calculate](batch-031-routes/finance-post-payback_calculate.md) | `/payback-period/calculate`, `/records/payback-period/calculate` |
| [POST payback_compare](batch-031-routes/finance-post-payback_compare.md) | `/payback-period/compare`, `/records/payback-period/compare` |
| [POST payback_average_cash_flow](batch-031-routes/finance-post-payback_average_cash_flow.md) | `/payback-period/average-cash-flow`, `/records/payback-period/average-cash-flow` |
| [POST analyze_continue_shutdown](batch-031-routes/finance-post-analyze_continue_shutdown.md) | `/continue-shutdown-decision/analyze`, `/records/continue-shutdown-decision/analyze` |
| [POST quick_continue_shutdown](batch-031-routes/finance-post-quick_continue_shutdown.md) | `/continue-shutdown-decision/quick-analysis`, `/records/continue-shutdown-decision/quick-analysis` |
| [GET continue_shutdown_decisions](batch-031-routes/finance-get-continue_shutdown_decisions.md) | `/continue-shutdown-decision/decisions`, `/records/continue-shutdown-decision/decisions` |
| [GET continue_shutdown_decision](batch-031-routes/finance-get-continue_shutdown_decision.md) | `/continue-shutdown-decision/decisions/:decision_id`, `/records/continue-shutdown-decision/decisions/:decision_id` |
| [POST add_cash_account](batch-031-routes/treasury-post-add_cash_account.md) | `/records/cash-optimization/accounts`, `/cash-optimization/accounts` |
| [GET company_cash_accounts](batch-031-routes/treasury-get-company_cash_accounts.md) | `/records/cash-optimization/accounts/:company_id`, `/cash-optimization/accounts/:company_id` |
| [POST run_cash_optimization](batch-031-routes/treasury-post-run_cash_optimization.md) | `/records/cash-optimization/optimize/:company_id`, `/cash-optimization/optimize/:company_id` |
| [GET company_cash_suggestions](batch-031-routes/treasury-get-company_cash_suggestions.md) | `/records/cash-optimization/suggestions/:company_id`, `/cash-optimization/suggestions/:company_id` |
| [POST create_appropriation](batch-031-routes/budget-post-create_appropriation.md) | `/records/appropriation-control/appropriations`, `/appropriation-control/appropriations` |
| [GET company_appropriations](batch-031-routes/budget-get-company_appropriations.md) | `/records/appropriation-control/appropriations/:company_id`, `/appropriation-control/appropriations/:company_id` |
| [POST appropriation_transaction](batch-031-routes/budget-post-appropriation_transaction.md) | `/records/appropriation-control/transactions`, `/appropriation-control/transactions` |
| [GET appropriation_check](batch-031-routes/budget-get-appropriation_check.md) | `/records/appropriation-control/check/:appropriation_id`, `/appropriation-control/check/:appropriation_id` |
| [POST analyze_scenarios](batch-031-routes/budget-post-analyze_scenarios.md) | `/records/scenario-analysis/analyze`, `/scenario-analysis/analyze` |
| [POST open_scenario](batch-031-routes/budget-post-open_scenario.md) | `/records/scenario-analysis/scenarios`, `/scenario-analysis/scenarios` |
| [GET scenarios_for_company](batch-031-routes/budget-get-scenarios_for_company.md) | `/records/scenario-analysis/scenarios/:company_id`, `/scenario-analysis/scenarios/:company_id` |
| [GET compare_scenarios](batch-031-routes/budget-get-compare_scenarios.md) | `/records/scenario-analysis/compare/:company_id`, `/scenario-analysis/compare/:company_id` |
| [POST run_sensitivity](batch-031-routes/budget-post-run_sensitivity.md) | `/records/sensitivity-analysis/analyze`, `/sensitivity-analysis/analyze` |
| [GET sensitivity_analyses](batch-031-routes/budget-get-sensitivity_analyses.md) | `/records/sensitivity-analysis/analyses/:company_id`, `/sensitivity-analysis/analyses/:company_id` |
| [GET model_scenarios](batch-031-routes/budget-get-model_scenarios.md) | `/records/scenario-modeling/scenarios`, `/scenario-modeling/scenarios` |
| [POST open_model_scenario](batch-031-routes/budget-post-open_model_scenario.md) | `/records/scenario-modeling/scenarios`, `/scenario-modeling/scenarios` |
| [GET one_model_scenario](batch-031-routes/budget-get-one_model_scenario.md) | `/records/scenario-modeling/scenarios/:scenario_id`, `/scenario-modeling/scenarios/:scenario_id` |
| [PUT change_model_scenario](batch-031-routes/budget-put-change_model_scenario.md) | `/records/scenario-modeling/scenarios/:scenario_id`, `/scenario-modeling/scenarios/:scenario_id` |
| [DELETE drop_model_scenario](batch-031-routes/budget-delete-drop_model_scenario.md) | `/records/scenario-modeling/scenarios/:scenario_id`, `/scenario-modeling/scenarios/:scenario_id` |
| [GET model_rules](batch-031-routes/budget-get-model_rules.md) | `/records/scenario-modeling/rules`, `/scenario-modeling/rules` |
| [POST open_rule](batch-031-routes/budget-post-open_rule.md) | `/records/scenario-modeling/rules`, `/scenario-modeling/rules` |
| [GET one_rule](batch-031-routes/budget-get-one_rule.md) | `/records/scenario-modeling/rules/:rule_id`, `/scenario-modeling/rules/:rule_id` |
| [PUT change_rule](batch-031-routes/budget-put-change_rule.md) | `/records/scenario-modeling/rules/:rule_id`, `/scenario-modeling/rules/:rule_id` |
| [DELETE drop_rule](batch-031-routes/budget-delete-drop_rule.md) | `/records/scenario-modeling/rules/:rule_id`, `/scenario-modeling/rules/:rule_id` |
| [POST run_what_if](batch-031-routes/budget-post-run_what_if.md) | `/records/scenario-modeling/what-if`, `/scenario-modeling/what-if` |
| [GET one_what_if](batch-031-routes/budget-get-one_what_if.md) | `/records/scenario-modeling/what-if/:analysis_id`, `/scenario-modeling/what-if/:analysis_id` |
| [GET what_if_for_scenario](batch-031-routes/budget-get-what_if_for_scenario.md) | `/records/scenario-modeling/what-if/scenario/:scenario_id`, `/scenario-modeling/what-if/scenario/:scenario_id` |
| [POST run_model_sweep](batch-031-routes/budget-post-run_model_sweep.md) | `/records/scenario-modeling/sensitivity`, `/scenario-modeling/sensitivity` |
| [POST compare_model_scenarios](batch-031-routes/budget-post-compare_model_scenarios.md) | `/records/scenario-modeling/compare`, `/scenario-modeling/compare` |
| [POST create_fund](batch-031-routes/npo-post-create_fund.md) | `/fund-accounting/funds`, `/records/fund-accounting/funds` |
| [GET company_funds](batch-031-routes/npo-get-company_funds.md) | `/fund-accounting/funds/:company_id`, `/records/fund-accounting/funds/:company_id` |
| [POST record_fund_movement](batch-031-routes/npo-post-record_fund_movement.md) | `/fund-accounting/transactions`, `/records/fund-accounting/transactions` |
| [GET fund_movements](batch-031-routes/npo-get-fund_movements.md) | `/fund-accounting/transactions/:fund_id`, `/records/fund-accounting/transactions/:fund_id` |
| [POST create_reconstruction](batch-031-routes/equity-post-create_reconstruction.md) | `/capital-reconstruction/reconstructions/create`, `/records/capital-reconstruction/reconstructions/create` |
| [POST add_reconstruction_adjustment](batch-031-routes/equity-post-add_reconstruction_adjustment.md) | `/capital-reconstruction/reconstructions/:reconstruction_id/adjustments/add`, `/records/capital-reconstruction/reconstructions/:reconstruction_id/adjustments/add` |
| [POST add_reconstruction_conversion](batch-031-routes/equity-post-add_reconstruction_conversion.md) | `/capital-reconstruction/reconstructions/:reconstruction_id/reserve-conversions/add`, `/records/capital-reconstruction/reconstructions/:reconstruction_id/reserve-conversions/add` |
| [POST approve_reconstruction](batch-031-routes/equity-post-approve_reconstruction.md) | `/capital-reconstruction/reconstructions/:reconstruction_id/approve`, `/records/capital-reconstruction/reconstructions/:reconstruction_id/approve` |
| [GET capital_reconstructions](batch-031-routes/equity-get-capital_reconstructions.md) | `/capital-reconstruction/reconstructions`, `/records/capital-reconstruction/reconstructions` |
| [GET reconstruction_scheme](batch-031-routes/equity-get-reconstruction_scheme.md) | `/capital-reconstruction/reconstructions/:reconstruction_id`, `/records/capital-reconstruction/reconstructions/:reconstruction_id` |
| [GET reconstruction_company_summary](batch-031-routes/equity-get-reconstruction_company_summary.md) | `/capital-reconstruction/summary/:company_id`, `/records/capital-reconstruction/summary/:company_id` |
| [POST create_debenture_class](batch-031-routes/equity-post-create_debenture_class.md) | `/debentures/classes/create`, `/records/debentures/classes/create` |
| [POST issue_debentures](batch-031-routes/equity-post-issue_debentures.md) | `/debentures/classes/:class_id/issue`, `/records/debentures/classes/:class_id/issue` |
| [POST accrue_debenture_interest](batch-031-routes/equity-post-accrue_debenture_interest.md) | `/debentures/classes/:class_id/interest/accrue`, `/records/debentures/classes/:class_id/interest/accrue` |
| [POST pay_debenture_interest](batch-031-routes/equity-post-pay_debenture_interest.md) | `/debentures/interest/:interest_id/pay`, `/records/debentures/interest/:interest_id/pay` |
| [POST redeem_debentures](batch-031-routes/equity-post-redeem_debentures.md) | `/debentures/classes/:class_id/redeem`, `/records/debentures/classes/:class_id/redeem` |
| [GET debenture_classes](batch-031-routes/equity-get-debenture_classes.md) | `/debentures/classes`, `/records/debentures/classes` |
| [GET debenture_issues](batch-031-routes/equity-get-debenture_issues.md) | `/debentures/issues`, `/records/debentures/issues` |
| [GET debenture_interest](batch-031-routes/equity-get-debenture_interest.md) | `/debentures/interest`, `/records/debentures/interest` |
| [POST issue_share_capital](batch-031-routes/equity-post-issue_share_capital.md) | `/issued-share-capital/issue`, `/records/issued-share-capital/issue` |
| [POST register_shareholder](batch-031-routes/equity-post-register_shareholder.md) | `/issued-share-capital/shareholders/register`, `/records/issued-share-capital/shareholders/register` |
| [GET company_shareholders](batch-031-routes/equity-get-company_shareholders.md) | `/issued-share-capital/shareholders/:company_id`, `/records/issued-share-capital/shareholders/:company_id` |
| [GET company_share_issues](batch-031-routes/equity-get-company_share_issues.md) | `/issued-share-capital/issues/:company_id`, `/records/issued-share-capital/issues/:company_id` |
| [GET issued_capital_summary](batch-031-routes/equity-get-issued_capital_summary.md) | `/issued-share-capital/summary/:company_id`, `/records/issued-share-capital/summary/:company_id` |
| [POST create_investment](batch-031-routes/finance-post-create_investment.md) | `/initial-investment/create`, `/records/initial-investment/create` |
| [POST simple_investment](batch-031-routes/finance-post-simple_investment.md) | `/initial-investment/simple`, `/records/initial-investment/simple` |
| [POST investment_with_capital_allowance](batch-031-routes/finance-post-investment_with_capital_allowance.md) | `/initial-investment/with-capital-allowance`, `/records/initial-investment/with-capital-allowance` |
| [GET list_investments](batch-031-routes/finance-get-list_investments.md) | `/initial-investment/list`, `/records/initial-investment/list` |
| [GET get_investment](batch-031-routes/finance-get-get_investment.md) | `/initial-investment/get/:investment_id`, `/records/initial-investment/get/:investment_id` |
| [POST initiate_redemption](batch-031-routes/equity-post-initiate_redemption.md) | `/share-redemption/redemptions/initiate`, `/records/share-redemption/redemptions/initiate` |
| [POST record_fresh_issue](batch-031-routes/equity-post-record_fresh_issue.md) | `/share-redemption/redemptions/:redemption_id/fresh-issue`, `/records/share-redemption/redemptions/:redemption_id/fresh-issue` |
| [POST complete_redemption](batch-031-routes/equity-post-complete_redemption.md) | `/share-redemption/redemptions/:redemption_id/complete`, `/records/share-redemption/redemptions/:redemption_id/complete` |
| [GET list_share_redemptions](batch-031-routes/equity-get-list_share_redemptions.md) | `/share-redemption/redemptions`, `/records/share-redemption/redemptions` |
| [GET share_redemption_detail](batch-031-routes/equity-get-share_redemption_detail.md) | `/share-redemption/redemptions/:redemption_id`, `/records/share-redemption/redemptions/:redemption_id` |
| [GET crr_requirements](batch-031-routes/equity-get-crr_requirements.md) | `/share-redemption/crr-requirements`, `/records/share-redemption/crr-requirements` |
| [GET treasury_analytics_health](batch-031-routes/treasury-get-treasury_analytics_health.md) | `/treasury-analytics/health` |
| [GET npo_funds](batch-031-routes/npo-get-npo_funds.md) | `/npo/funds/`, `/npo/funds` |
| [POST create_npo_fund](batch-031-routes/npo-post-create_npo_fund.md) | `/npo/funds/`, `/npo/funds` |
| [GET npo_fund](batch-031-routes/npo-get-npo_fund.md) | `/npo/funds/:fund_id` |
| [GET npo_fund_transactions](batch-031-routes/npo-get-npo_fund_transactions.md) | `/npo/funds/:fund_id/transactions/` |
| [POST record_npo_fund_transaction](batch-031-routes/npo-post-record_npo_fund_transaction.md) | `/npo/funds/:fund_id/transactions/` |
| [POST restrict_npo_fund](batch-031-routes/npo-post-restrict_npo_fund.md) | `/npo/funds/:fund_id/restrictions/` |
| [POST create_npo_net_assets](batch-031-routes/npo-post-create_npo_net_assets.md) | `/npo/net-assets/` |
| [GET npo_net_assets_on](batch-031-routes/npo-get-npo_net_assets_on.md) | `/npo/net-assets/:as_of_date` |
| [GET npo_donations](batch-031-routes/npo-get-npo_donations.md) | `/npo/donations/` |
| [POST create_npo_donation](batch-031-routes/npo-post-create_npo_donation.md) | `/npo/donations/` |
| [GET npo_grants](batch-031-routes/npo-get-npo_grants.md) | `/npo/grants/` |
| [POST create_npo_grant](batch-031-routes/npo-post-create_npo_grant.md) | `/npo/grants/` |
| [GET npo_grant](batch-031-routes/npo-get-npo_grant.md) | `/npo/grants/:grant_id` |
| [POST record_npo_drawdown](batch-031-routes/npo-post-record_npo_drawdown.md) | `/npo/grants/:grant_id/drawdowns/` |
| [GET npo_projects](batch-031-routes/npo-get-npo_projects.md) | `/npo/projects/` |
| [POST create_npo_project](batch-031-routes/npo-post-create_npo_project.md) | `/npo/projects/` |
| [GET npo_project](batch-031-routes/npo-get-npo_project.md) | `/npo/projects/:project_id` |
| [GET npo_programs](batch-031-routes/npo-get-npo_programs.md) | `/npo/programs/` |
| [POST create_npo_program](batch-031-routes/npo-post-create_npo_program.md) | `/npo/programs/` |
| [GET npo_donors](batch-031-routes/npo-get-npo_donors.md) | `/npo/donors/` |
| [POST create_npo_donor](batch-031-routes/npo-post-create_npo_donor.md) | `/npo/donors/` |
| [GET npo_donor](batch-031-routes/npo-get-npo_donor.md) | `/npo/donors/:donor_id` |
| [GET npo_budgets](batch-031-routes/npo-get-npo_budgets.md) | `/npo/budgets/` |
| [POST create_npo_budget](batch-031-routes/npo-post-create_npo_budget.md) | `/npo/budgets/` |
| [POST add_npo_budget_line](batch-031-routes/npo-post-add_npo_budget_line.md) | `/npo/budgets/:budget_id/lines/` |
| [GET npo_internal_controls](batch-031-routes/npo-get-npo_internal_controls.md) | `/npo/internal-controls/` |
| [POST create_npo_internal_control](batch-031-routes/npo-post-create_npo_internal_control.md) | `/npo/internal-controls/` |
| [GET npo_audit_reports](batch-031-routes/npo-get-npo_audit_reports.md) | `/npo/audit-reports/` |
| [POST create_npo_audit_report](batch-031-routes/npo-post-create_npo_audit_report.md) | `/npo/audit-reports/` |
| [POST create_npo_program_metric](batch-031-routes/npo-post-create_npo_program_metric.md) | `/npo/program-metrics/` |
| [POST create_npo_impact_measurement](batch-031-routes/npo-post-create_npo_impact_measurement.md) | `/npo/impact-measurements/` |
| [POST npo_sroi_analysis](batch-031-routes/npo-post-npo_sroi_analysis.md) | `/npo/sroi-analyses/` |
| [GET npo_volunteer_records](batch-031-routes/npo-get-npo_volunteer_records.md) | `/npo/volunteer-records/` |
| [POST create_npo_volunteer_record](batch-031-routes/npo-post-create_npo_volunteer_record.md) | `/npo/volunteer-records/` |
| [GET npo_statement_of_activities](batch-031-routes/npo-get-npo_statement_of_activities.md) | `/npo/statements/activities/` |
| [POST create_npo_statement_of_activities](batch-031-routes/npo-post-create_npo_statement_of_activities.md) | `/npo/statements/activities/` |
| [POST create_npo_statement_of_position](batch-031-routes/npo-post-create_npo_statement_of_position.md) | `/npo/statements/financial-position/` |
| [POST describe_npo_asset](batch-031-routes/npo-post-describe_npo_asset.md) | `/npo/assets/` |
| [GET npo_scale_orgs](batch-031-routes/npo-get-npo_scale_orgs.md) | `/npo-scale/orgs` |
| [POST create_npo_scale_org](batch-031-routes/npo-post-create_npo_scale_org.md) | `/npo-scale/orgs` |
| [GET npo_scale_org](batch-031-routes/npo-get-npo_scale_org.md) | `/npo-scale/orgs/:org_id` |
| [PATCH update_npo_scale_org](batch-031-routes/npo-patch-update_npo_scale_org.md) | `/npo-scale/orgs/:org_id` |
| [GET get_npo_scale_org_book](batch-031-routes/npo-get-get_npo_scale_org_book.md) | `/npo-scale/orgs/:org_id/book` |
| [POST post_npo_scale_org_book_link](batch-031-routes/npo-post-post_npo_scale_org_book_link.md) | `/npo-scale/orgs/:org_id/book/link` |
| [GET get_npo_scale_org_members](batch-031-routes/npo-get-get_npo_scale_org_members.md) | `/npo-scale/orgs/:org_id/members` |
| [POST post_npo_scale_org_member](batch-031-routes/npo-post-post_npo_scale_org_member.md) | `/npo-scale/orgs/:org_id/members` |
| [GET npo_scale_org_features](batch-031-routes/npo-get-npo_scale_org_features.md) | `/npo-scale/orgs/:org_id/features` |
| [GET npo_scale_branches](batch-031-routes/npo-get-npo_scale_branches.md) | `/npo-scale/orgs/:org_id/branches` |
| [POST create_npo_scale_branch](batch-031-routes/npo-post-create_npo_scale_branch.md) | `/npo-scale/orgs/:org_id/branches` |
| [GET npo_scale_vendors](batch-031-routes/npo-get-npo_scale_vendors.md) | `/npo-scale/orgs/:org_id/vendors` |
| [POST add_npo_scale_vendor](batch-031-routes/npo-post-add_npo_scale_vendor.md) | `/npo-scale/orgs/:org_id/vendors` |
| [GET npo_scale_revenues](batch-031-routes/npo-get-npo_scale_revenues.md) | `/npo-scale/orgs/:org_id/revenues` |
| [POST record_npo_scale_revenue](batch-031-routes/npo-post-record_npo_scale_revenue.md) | `/npo-scale/orgs/:org_id/revenues` |
| [POST record_npo_scale_purchase](batch-031-routes/npo-post-record_npo_scale_purchase.md) | `/npo-scale/orgs/:org_id/purchases` |
| [POST pay_npo_scale_purchase](batch-031-routes/npo-post-pay_npo_scale_purchase.md) | `/npo-scale/orgs/:org_id/purchases/:purchase_id/pay` |
| [GET npo_scale_creditors](batch-031-routes/npo-get-npo_scale_creditors.md) | `/npo-scale/orgs/:org_id/reports/creditors` |
| [POST create_npo_scale_donor](batch-031-routes/npo-post-create_npo_scale_donor.md) | `/npo-scale/orgs/:org_id/donors` |
| [GET list_npo_scale_donors](batch-031-routes/npo-get-list_npo_scale_donors.md) | `/npo-scale/orgs/:org_id/donors` |
| [POST create_npo_scale_donation](batch-031-routes/npo-post-create_npo_scale_donation.md) | `/npo-scale/orgs/:org_id/donations` |
| [GET list_npo_scale_donations](batch-031-routes/npo-get-list_npo_scale_donations.md) | `/npo-scale/orgs/:org_id/donations` |
| [POST create_npo_scale_pledge](batch-031-routes/npo-post-create_npo_scale_pledge.md) | `/npo-scale/orgs/:org_id/pledges` |
| [POST run_npo_scale_pledges](batch-031-routes/npo-post-run_npo_scale_pledges.md) | `/npo-scale/orgs/:org_id/pledges/run` |
| [GET list_npo_scale_receipts](batch-031-routes/npo-get-list_npo_scale_receipts.md) | `/npo-scale/orgs/:org_id/receipts` |
| [GET npo_scale_receipt_pdf](batch-031-routes/npo-get-npo_scale_receipt_pdf.md) | `/npo-scale/orgs/:org_id/receipts/:receipt_id/pdf` |
| [GET verify_npo_scale_receipt](batch-031-routes/npo-get-verify_npo_scale_receipt.md) | `/npo-scale/receipts/verify/:token` |
| [GET public_npo_scale_holdings](batch-031-routes/npo-get-public_npo_scale_holdings.md) | `/npo-scale/public/holdings/:verify_code` |
| [POST create_npo_scale_expense](batch-031-routes/npo-post-create_npo_scale_expense.md) | `/npo-scale/orgs/:org_id/expenses` |
| [GET list_npo_scale_expenses](batch-031-routes/npo-get-list_npo_scale_expenses.md) | `/npo-scale/orgs/:org_id/expenses` |
| [PUT save_npo_scale_budget](batch-031-routes/npo-put-save_npo_scale_budget.md) | `/npo-scale/orgs/:org_id/budgets` |
| [POST create_npo_scale_compliance](batch-031-routes/npo-post-create_npo_scale_compliance.md) | `/npo-scale/orgs/:org_id/compliance` |
| [GET list_npo_scale_compliance](batch-031-routes/npo-get-list_npo_scale_compliance.md) | `/npo-scale/orgs/:org_id/compliance` |
| [POST create_npo_scale_balance_item](batch-031-routes/npo-post-create_npo_scale_balance_item.md) | `/npo-scale/orgs/:org_id/balance-items` |
| [POST add_npo_scale_shareholder](batch-031-routes/npo-post-add_npo_scale_shareholder.md) | `/npo-scale/orgs/:org_id/shareholders` |
| [GET list_npo_scale_shareholders](batch-031-routes/npo-get-list_npo_scale_shareholders.md) | `/npo-scale/orgs/:org_id/shareholders` |
| [POST add_npo_scale_director](batch-031-routes/npo-post-add_npo_scale_director.md) | `/npo-scale/orgs/:org_id/directors` |
| [GET list_npo_scale_directors](batch-031-routes/npo-get-list_npo_scale_directors.md) | `/npo-scale/orgs/:org_id/directors` |
| [POST declare_npo_scale_dividend](batch-031-routes/npo-post-declare_npo_scale_dividend.md) | `/npo-scale/orgs/:org_id/dividends` |
| [GET report_npo_scale_equity](batch-031-routes/npo-get-report_npo_scale_equity.md) | `/npo-scale/orgs/:org_id/reports/equity` |
| [POST add_npo_scale_partner](batch-031-routes/npo-post-add_npo_scale_partner.md) | `/npo-scale/orgs/:org_id/partners` |
| [GET list_npo_scale_partners](batch-031-routes/npo-get-list_npo_scale_partners.md) | `/npo-scale/orgs/:org_id/partners` |
| [POST draw_npo_scale_partner](batch-031-routes/npo-post-draw_npo_scale_partner.md) | `/npo-scale/orgs/:org_id/partners/:partner_id/draws` |
| [GET report_npo_scale_capital_accounts](batch-031-routes/npo-get-report_npo_scale_capital_accounts.md) | `/npo-scale/orgs/:org_id/reports/capital-accounts` |
| [GET report_npo_scale_activities](batch-031-routes/npo-get-report_npo_scale_activities.md) | `/npo-scale/orgs/:org_id/reports/activities` |
| [GET report_npo_scale_functional](batch-031-routes/npo-get-report_npo_scale_functional.md) | `/npo-scale/orgs/:org_id/reports/functional-expenses` |
| [GET report_npo_scale_position](batch-031-routes/npo-get-report_npo_scale_position.md) | `/npo-scale/orgs/:org_id/reports/position` |
| [GET report_npo_scale_budget](batch-031-routes/npo-get-report_npo_scale_budget.md) | `/npo-scale/orgs/:org_id/reports/budget-vs-actual` |
| [GET report_npo_scale_consolidated](batch-031-routes/npo-get-report_npo_scale_consolidated.md) | `/npo-scale/orgs/:org_id/reports/consolidated` |
| [GET activities](batch-031-routes/budget-get-activities.md) | `/activity-based-budget/activities` |
| [POST define_activity](batch-031-routes/budget-post-define_activity.md) | `/activity-based-budget/activities` |
| [GET activity_budgets](batch-031-routes/budget-get-activity_budgets.md) | `/activity-based-budget/budgets` |
| [POST create_activity_budget](batch-031-routes/budget-post-create_activity_budget.md) | `/activity-based-budget/budgets` |
| [GET one_activity_budget](batch-031-routes/budget-get-one_activity_budget.md) | `/activity-based-budget/budgets/:budget_id` |
| [PUT approve_activity_budget](batch-031-routes/budget-put-approve_activity_budget.md) | `/activity-based-budget/budgets/:budget_id/approve` |
