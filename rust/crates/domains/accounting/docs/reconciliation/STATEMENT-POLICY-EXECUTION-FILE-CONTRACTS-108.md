# Expanded statement, policy, perspective and execution contracts — 108

Proposed logical files; signatures and upstream interfaces remain unverified. All use shared recognition and posting intent, canonical Common contracts and admitted Calculations only. No consumer-name dispatch. Each failure returns typed evidence and never fabricates a committed result.

## src/statements/financial_position.rs
- Legacy anchors: `balance_sheet.rs`.
- Input: Snapshot carrying amounts, effective classifications and reporting scope.
- Output: Assets, liabilities and equity lines with completeness.
- Boundary: No independent balances or tolerance plugs.
- Acceptance: Missing liability partition blocks complete result.

## src/statements/performance.rs
- Legacy anchors: `trading_account.rs; ledger_book.rs`.
- Input: Signed income and expense positions and framework mapping.
- Output: Profit or loss and other comprehensive income lines.
- Boundary: No account-name inference or duplicate ledger aggregation.
- Acceptance: Negative revenue remains signed; OCI not silently included in profit.

## src/statements/cash_flows.rs
- Legacy anchors: `cash_flow.rs; cash_flow_schedule.rs`.
- Input: Opening and closing cash snapshots, movement evidence, classification policy.
- Output: Operating, investing and financing flows and reconciliation.
- Boundary: No cashbook balance mutation or forecast as actual.
- Acceptance: Internal cash transfer contributes zero net cash flow.

## src/statements/equity_movements.rs
- Legacy anchors: `company_accounting.rs`.
- Input: Opening equity, recognised movements, ownership scope.
- Output: Reconciled changes in equity.
- Boundary: No shareholder registry or dividend execution.
- Acceptance: Opening 100 plus profit 30 less distribution 10 yields 120.

## src/statements/budget_comparison.rs
- Legacy anchors: `departments.rs; fund_accounting.rs`.
- Input: Approved budget revision and comparable actual snapshot.
- Output: Accounting basis reconciliation and variance lines.
- Boundary: Budgeting owns plans; Common owns arithmetic.
- Acceptance: Different budget basis requires explicit reconciliation.

## src/statements/notes.rs
- Legacy anchors: `ifrs_reports.rs`.
- Input: Disclosure facts, judgments and statement line references.
- Output: Versioned note semantics and cross references.
- Boundary: No document rendering or invented mandatory disclosure.
- Acceptance: Missing required note evidence blocks certification.

## src/policy/applicability.rs
- Legacy anchors: `standards.rs`.
- Input: Framework, jurisdiction evidence, effective date and entity context.
- Output: Applicable requirement references or indeterminate.
- Boundary: Regulatory owns legal applicability; Common owns standards references.
- Acceptance: Unknown jurisdiction never defaults to IFRS.

## src/policy/framework_mapping.rs
- Legacy anchors: `standards.rs; chart.rs`.
- Input: Versioned canonical classifications and framework requirements.
- Output: Accounting mapping and unresolved differences.
- Boundary: No duplicate standards catalogue or classification registry.
- Acceptance: Unmapped material position blocks complete mapping.

## src/policy/estimates.rs
- Legacy anchors: `depreciation.rs; doubtful_debts.rs`.
- Input: Prior estimate, new evidence and effective policy.
- Output: Prospective revision or error-review decision.
- Boundary: No valuation or actuarial engine.
- Acceptance: New useful life evidence does not rewrite prior committed depreciation.

## src/policy/materiality.rs
- Legacy anchors: `ifrs_reports.rs; standards.rs`.
- Input: Quantitative evidence, qualitative factors and approved policy.
- Output: Documented materiality judgment.
- Boundary: No fixed universal threshold or override of ledger invariants.
- Acceptance: Small related-party item may be material.

## src/perspectives/management.rs
- Legacy anchors: `measures.rs; departments.rs`.
- Input: Recognised positions and approved analytical scope.
- Output: Management accounting classifications and attributable results.
- Boundary: No analytics engine or duplicate postings.
- Acceptance: Two views of one expense retain one recognition identity.

## src/perspectives/segments.rs
- Legacy anchors: `departments.rs`.
- Input: Effective segment assignments and recognised positions.
- Output: Segment lines and reconciliation to entity totals.
- Boundary: No organisational registry or arbitrary allocation.
- Acceptance: Unallocated expense remains explicit.

## src/perspectives/responsibility.rs
- Legacy anchors: `departments.rs`.
- Input: Responsibility scope, authorised allocation and actuals.
- Output: Responsibility accounting view.
- Boundary: No HR hierarchy or costing engine.
- Acceptance: Changed manager does not rewrite historical responsibility.

## src/execution/distributed_scope.rs
- Legacy anchors: `ledger_book.rs; accruals.rs`.
- Input: Authoritative scope, partition watermarks and policy revisions.
- Output: Accounting completeness and provisional eligibility decision.
- Boundary: No consensus, replication or distributed transaction engine.
- Acceptance: Missing partition prevents global completeness.

## src/execution/decision_revalidation.rs
- Legacy anchors: `ledger_book.rs; periods.rs`.
- Input: Prepared intent, original identity, current policy and authoritative preconditions.
- Output: Eligible submission or explicit stale decision.
- Boundary: No independent commit or security enforcement.
- Acceptance: Policy change after approval requires re-evaluation without new retry identity.
