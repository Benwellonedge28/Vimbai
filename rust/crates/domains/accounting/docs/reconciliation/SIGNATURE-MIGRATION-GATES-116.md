# Signature migration gates 116

All legacy signatures remain available until caller migration is evidenced. Graph and BookScope are compatibility inputs, not permission to bypass trusted context. Value payloads must be validated at the boundary. StoreError must preserve explicit failure; never return fabricated success.

| Symbols | Proposed destination and gate |
|---|---|
| create_company, list_companies, get_company, update_company | compatibility/legacy_api.rs; reference authoritative entity records, preserve IDs and revisions |
| register_shareholder, list_shareholders, shareholder_register | compatibility/legacy_api.rs; delegate ownership facts, no independent legal register |
| create_share_capital, list_share_capital, record_capital_transaction, list_capital_transactions | treatments/equity.rs; distinguish proposal from durable commitment, reconcile nominal and premium amounts |
| declare_dividend, list_dividends, pay_dividend, dividend_payments, dividend_history | treatments/equity.rs; distinguish declaration, obligation and observed settlement; no transfer execution, no fixed withholding rate |
| record_retained_earnings, retained_earnings, create_reserve, reserves | treatments/equity.rs; derive from committed effects, preserve history |
| equity_statement | statements/equity_movements.rs; one complete historical snapshot |
| create_department, list_departments, get_department, update_department, department_hierarchy | perspectives/dimensions.rs; reference organisational facts, stable IDs, reject cycles |
| create_allocation_rule, list_allocation_rules, deactivate_allocation_rule, create_cost_pool, list_cost_pools, get_cost_pool | compatibility/legacy_api.rs; operational Costing authority; accounting policy remains Accounting |
| run_allocation, allocation_results, cost_distribution | perspectives/responsibility.rs; consume authoritative allocation results, exact conservation, versioned runs, no destructive replacement |
| create_inter_department_bill, list_inter_department_bills, approve_inter_department_bill | perspectives/responsibility.rs; distinguish internal attribution from external liability; approval binds exact revision, no posting without receipt |
| department_financials, performance_report, compare_departments | perspectives/responsibility.rs; accounting figures from consistent snapshot, operational KPIs delegated to Analytics, numeric comparison not lexical |

## Acceptance gates (proposed, unexecuted)

1. Repeated dividend settlement observation produces one accounting effect; no payment instruction is sent.
2. Historical equity statement excludes later reserve movements and reports missing evidence explicitly.
3. Allocation of 100.00 across three equal recipients conserves 100.00 with deterministic residual assignment using canonical arithmetic.
4. Repeated allocation run preserves original results; revised run links to predecessor rather than deleting history.
5. Department hierarchy cycle is rejected without deleting existing identity.
6. Internal bill approval without commitment evidence remains approved, not posted.
7. Unknown withholding requirement blocks final treatment rather than applying a default rate.
8. Department comparison orders 9 and 100 numerically and binds all values to the same reporting scope.

No Common or Calculations implementation files inspected. No repository writes. Proposed destinations require caller and upstream interface verification.
