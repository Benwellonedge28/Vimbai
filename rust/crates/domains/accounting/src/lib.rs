//! Accounting services: the cash flow statement, the trading account and suspense analysis. Statements that read recorded figures and compute the ones they publish, plus the corrections that clear a suspense balance.
//!
//! Services here:
//! * `cash-flow-statement-service`
//! * `accounting-service` (chart of accounts, journal, ledger, trial balance, statements)
//! * `accounting-standards-service` (the standards catalogue, configurations, policies, compliance)
//! * `departmental-accounting-service` (departments, cost pools, allocation, inter-department bills)
//! * `company-accounting-service` (companies, their register, capital, dividends, reserves, reports)
//! * `cashbook-service` (cash accounts, their entries, bank reconciliations, cash flow and position)
//! * `ifrs-reporting-service` (IFRS reports, their figures, and their disclosure notes)
//! * `intercompany-service` (group entities, the transactions between them, and their eliminations)
//! * `cash-flow-service` (a project's yearly flows, kept, with the standalone flow calculators)
//! * `balance-sheet-service` (the sheet, its three totals, and the ratios read off the latest)
//! * `fund-accounting-service` (funds with their derived net assets, and the transactions that
//!   re-derive them)
//! * `revenue-recognition-service` (contracts with their obligations, the allocation by standalone selling
//!   price, and recognition against one obligation at a time)
//! * `suspense-error-service`
//! * `trading-account-service`
//!
//! One crate per business domain, not one per service: these services were separate Python
//! containers that each carried a copy of the same models, the same database access and the same
//! arithmetic. Grouped, a domain shares one build, one test run and one place to look.

#![forbid(unsafe_code)]

pub mod accruals;
pub mod aged_payables;
pub mod aged_receivables;
pub mod ageing;
pub mod assets;
pub mod bad_debts;
pub mod balance_sheet;
pub mod bank_reconciliation;
pub mod bookkeeping;
pub mod cash_flow;
pub mod cash_flow_schedule;
mod cash_rounding;
pub mod cashbook;
pub mod chart;
pub mod company_accounting;
pub mod consolidation;
pub mod continuous;
pub mod contracts;
pub mod corrections;
pub mod cost_accounting;
pub mod departments;
pub mod depreciation;
pub mod dimensions;
pub mod distributed;
pub mod document_currency;
pub mod doubtful_debts;
pub mod equity;
pub mod error;
pub mod exchange;
pub mod expenses;
pub mod extensions;
pub mod facts;
pub mod find;
pub mod foreign_currency;
pub mod foundation;
pub mod fund_accounting;
pub mod fx_balances;
pub mod fx_revaluation;
pub mod fx_settlement;
pub mod governance;
pub mod ifrs_reports;
pub mod intercompany;
pub mod inventory_accounting;
pub mod ledger_book;
pub mod ledger_checks;
pub mod measures;
pub mod migration;
pub mod opening_balances;
pub mod payables;
pub mod payroll;
pub mod payroll_accounting;
pub mod periods;
pub mod policies;
pub mod ports;
pub mod principles;
pub mod progress;
pub mod public_sector;
pub mod queries;
pub mod receivables;
pub mod reconciliation;
pub mod reliability;
pub mod repeating_entries;
pub mod reporting;
pub mod revenue_recognition;
pub mod specialised;
pub mod standards;
pub mod stock_adjustments;
pub mod subsidiary_journals;
pub mod suspense;
pub mod tax;
pub mod tax_accounting;
pub mod tax_ledger;
pub mod taxes;
pub mod temporal;
pub mod trading_account;
pub mod universal;
pub mod year_end_close;
pub use balance_sheet::{
    generate as generate_balance_sheet, history as balance_sheet_history, latest_sheet,
    ratios as balance_sheet_ratios, totals as balance_sheet_totals,
};
pub use cash_flow_schedule::{
    build_entries as build_cash_flow_entries, create as create_cash_flow_schedule,
    cumulative_flows, get as get_cash_flow_schedule, list as list_cash_flow_schedules, net_flows,
    pair as pair_flows, total_of as cash_flow_total,
};
pub use cashbook::{
    cash_flow_summary, cash_position, cash_position_history, complete_reconciliation,
    create_account as create_cash_account, create_cash_flow_entry,
    create_entry as create_cash_entry, create_reconciliation as create_cash_reconciliation,
    get_account as get_cash_account, get_entry as get_cash_entry,
    get_reconciliation as get_cash_reconciliation, list_accounts as list_cash_accounts,
    list_cash_flow, list_entries as list_cash_entries,
    list_reconciliations as list_cash_reconciliations,
    outstanding_items as cash_reconciliation_outstanding, post_entry as post_cash_entry,
    summary as cashbook_summary, update_account as update_cash_account,
    void_entry as void_cash_entry,
};
pub use company_accounting::{
    create_company, create_reserve as create_company_reserve, create_share_capital,
    declare_dividend, dividend_history, dividend_payments, equity_statement, get_company,
    list_capital_transactions, list_companies, list_dividends, list_share_capital,
    list_shareholders, pay_dividend, record_capital_transaction, record_retained_earnings,
    register_shareholder, reserves as company_reserves, retained_earnings, shareholder_register,
    update_company,
};
pub use departments::{
    allocation_results, approve_inter_department_bill, compare_departments, cost_distribution,
    create_allocation_rule, create_cost_pool, create_department, create_inter_department_bill,
    deactivate_allocation_rule, department_financials, department_hierarchy, get_cost_pool,
    get_department, list_allocation_rules, list_cost_pools, list_departments,
    list_inter_department_bills, performance_report, run_allocation, update_department,
};
pub use fund_accounting::{
    create_fund, list_funds, list_transactions as list_fund_transactions,
    net_assets as fund_net_assets, record_transaction as record_fund_transaction,
    totals as fund_totals,
};
pub use ifrs_reports::{
    add_note as add_ifrs_note, approve_report as approve_ifrs_report,
    create_report as create_ifrs_report, drill_back as ifrs_report_line,
    export_report as export_ifrs_report, get_report as get_ifrs_report,
    list_notes as list_ifrs_notes, list_reports as list_ifrs_reports,
    prepare_report as prepare_ifrs_report,
};
pub use intercompany::{
    create_entity as create_intercompany_entity,
    create_transaction as create_intercompany_transaction, list_eliminations,
    list_entities as list_intercompany_entities,
    list_transactions as list_intercompany_transactions,
    match_transactions as match_intercompany_transactions,
};
pub use ledger_book::{
    account_balance, account_period_activity, balance_sheet, create_account, create_entry,
    delete_account, delete_entry, general_ledger, get_account, get_entry, income_statement,
    ledger_report, list_accounts, list_entries, trial_balance, update_account, update_entry,
    verify_chain,
};
pub use revenue_recognition::{
    allocate_price, create_contract as create_revenue_contract,
    list_contracts as list_revenue_contracts, recognise, recognise_revenue, revenue_summary,
};
pub use standards::{
    account_mappings, activate_standard, add_account_mapping, compare_standards,
    compliance_history, configure_organization, create_policy, deactivate_standard,
    disclosure_requirements, get_configuration, get_standard, list_policies, list_standards,
    measurement_guide, policy_editions, policy_for_area, run_compliance_check, standard_categories,
    standard_requirements, update_configuration,
};
