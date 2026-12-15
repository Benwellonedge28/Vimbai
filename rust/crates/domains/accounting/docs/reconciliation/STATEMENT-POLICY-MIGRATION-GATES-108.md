# Batch 108 migration and acceptance gates

All scenarios are proposed and unexecuted. Legacy anchors identify source modules for investigation, not verified function-level migration.

### B108-01 — statements/financial_position
Given authoritative inputs and effective policy, verify: Missing liability partition blocks complete result. Also verify legacy callers retain valid behavior, incomplete evidence is explicit, and no duplicate posting occurs. Migration anchor: balance_sheet.rs.

### B108-02 — statements/performance
Given authoritative inputs and effective policy, verify: Negative revenue remains signed; OCI not silently included in profit. Also verify legacy callers retain valid behavior, incomplete evidence is explicit, and no duplicate posting occurs. Migration anchor: trading_account.rs; ledger_book.rs.

### B108-03 — statements/cash_flows
Given authoritative inputs and effective policy, verify: Internal cash transfer contributes zero net cash flow. Also verify legacy callers retain valid behavior, incomplete evidence is explicit, and no duplicate posting occurs. Migration anchor: cash_flow.rs; cash_flow_schedule.rs.

### B108-04 — statements/equity_movements
Given authoritative inputs and effective policy, verify: Opening 100 plus profit 30 less distribution 10 yields 120. Also verify legacy callers retain valid behavior, incomplete evidence is explicit, and no duplicate posting occurs. Migration anchor: company_accounting.rs.

### B108-05 — statements/budget_comparison
Given authoritative inputs and effective policy, verify: Different budget basis requires explicit reconciliation. Also verify legacy callers retain valid behavior, incomplete evidence is explicit, and no duplicate posting occurs. Migration anchor: departments.rs; fund_accounting.rs.

### B108-06 — statements/notes
Given authoritative inputs and effective policy, verify: Missing required note evidence blocks certification. Also verify legacy callers retain valid behavior, incomplete evidence is explicit, and no duplicate posting occurs. Migration anchor: ifrs_reports.rs.

### B108-07 — policy/applicability
Given authoritative inputs and effective policy, verify: Unknown jurisdiction never defaults to IFRS. Also verify legacy callers retain valid behavior, incomplete evidence is explicit, and no duplicate posting occurs. Migration anchor: standards.rs.

### B108-08 — policy/framework_mapping
Given authoritative inputs and effective policy, verify: Unmapped material position blocks complete mapping. Also verify legacy callers retain valid behavior, incomplete evidence is explicit, and no duplicate posting occurs. Migration anchor: standards.rs; chart.rs.

### B108-09 — policy/estimates
Given authoritative inputs and effective policy, verify: New useful life evidence does not rewrite prior committed depreciation. Also verify legacy callers retain valid behavior, incomplete evidence is explicit, and no duplicate posting occurs. Migration anchor: depreciation.rs; doubtful_debts.rs.

### B108-10 — policy/materiality
Given authoritative inputs and effective policy, verify: Small related-party item may be material. Also verify legacy callers retain valid behavior, incomplete evidence is explicit, and no duplicate posting occurs. Migration anchor: ifrs_reports.rs; standards.rs.

### B108-11 — perspectives/management
Given authoritative inputs and effective policy, verify: Two views of one expense retain one recognition identity. Also verify legacy callers retain valid behavior, incomplete evidence is explicit, and no duplicate posting occurs. Migration anchor: measures.rs; departments.rs.

### B108-12 — perspectives/segments
Given authoritative inputs and effective policy, verify: Unallocated expense remains explicit. Also verify legacy callers retain valid behavior, incomplete evidence is explicit, and no duplicate posting occurs. Migration anchor: departments.rs.

### B108-13 — perspectives/responsibility
Given authoritative inputs and effective policy, verify: Changed manager does not rewrite historical responsibility. Also verify legacy callers retain valid behavior, incomplete evidence is explicit, and no duplicate posting occurs. Migration anchor: departments.rs.

### B108-14 — execution/distributed_scope
Given authoritative inputs and effective policy, verify: Missing partition prevents global completeness. Also verify legacy callers retain valid behavior, incomplete evidence is explicit, and no duplicate posting occurs. Migration anchor: ledger_book.rs; accruals.rs.

### B108-15 — execution/decision_revalidation
Given authoritative inputs and effective policy, verify: Policy change after approval requires re-evaluation without new retry identity. Also verify legacy callers retain valid behavior, incomplete evidence is explicit, and no duplicate posting occurs. Migration anchor: ledger_book.rs; periods.rs.
