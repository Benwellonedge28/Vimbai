<!-- Src Fiscal Reconciliation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named fiscal reconciliation module interfaces, including `accounting_statistics_bridge.rs`, `appropriation_reconciliation.rs`, `budget_accounting_bridge.rs`, `budget_execution_reconciliation.rs`, `commitment_reconciliation.rs`, `consolidation_reconciliation.rs`, `debt_reference_reconciliation.rs`, `discrepancy.rs`, `discrepancy_resolution.rs`, `expenditure_reconciliation.rs`, `fund_reconciliation.rs`, `revenue_reconciliation.rs`, `stock_flow_reconciliation.rs`, `transfer_reconciliation.rs`, `treasury_reference_reconciliation.rs`, `verification.rs`. The pinned owner design declares `src/fiscal_reconciliation/mod.rs` at line 2698.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Map scopes, exact currencies and institutional boundary explicitly. Statistical bridge or elimination is a report adjustment, not a source ledger mutation. Reconcile qualified originals and paired references, not totals alone; publish unresolved residual and basis. Expose these declared child interfaces: `accounting_statistics_bridge.rs`, `appropriation_reconciliation.rs`, `budget_accounting_bridge.rs`, `budget_execution_reconciliation.rs`, `cash_accrual_bridge.rs`, `commitment_reconciliation.rs`, `consolidation_reconciliation.rs`, `debt_reference_reconciliation.rs`, `discrepancy.rs`, `discrepancy_resolution.rs`, `expenditure_reconciliation.rs`, `fund_reconciliation.rs`, `revenue_reconciliation.rs`, `stock_flow_reconciliation.rs`, `transfer_reconciliation.rs`, `treasury_reference_reconciliation.rs`, `verification.rs`. Importing them does not grant fiscal authority or perform an effect. Expose each previously verified child interface only in its declared role: `accounting_statistics_bridge.rs`, `appropriation_reconciliation.rs`, `budget_accounting_bridge.rs`, `budget_execution_reconciliation.rs`, `commitment_reconciliation.rs`, `consolidation_reconciliation.rs`, `debt_reference_reconciliation.rs`, `discrepancy.rs`, `discrepancy_resolution.rs`, `expenditure_reconciliation.rs`, `fund_reconciliation.rs`, `revenue_reconciliation.rs`, `stock_flow_reconciliation.rs`, `transfer_reconciliation.rs`, `treasury_reference_reconciliation.rs`, `verification.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified Accounting, budget and statistical snapshots
   ↓
Src Fiscal Reconciliation module boundary
   ↓
reconciled fiscal views and reporting
~~~

# Scalability

No semantic limit is imposed on eligible fiscal reconciliation module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `MappingAmbiguous`, `PairMissing`, `CoverageUnverified`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `SnapshotId`, `MappingEdition`, `SourceKey`, `CounterpartyRef`, `Currency`, `CoverageStatus`, `OriginalAmount`, `BridgeAdjustment`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. Two snapshots total the same amount but a loan is tied to a wrong counterparty. Cutoff reconciliation and elimination are blocked for that item; neither source ledger changes. In a synthetic composition fixture, import each previously qualified child (`accounting_statistics_bridge.rs`, `appropriation_reconciliation.rs`, `budget_accounting_bridge.rs`, `budget_execution_reconciliation.rs`, `commitment_reconciliation.rs`, `consolidation_reconciliation.rs`, `debt_reference_reconciliation.rs`, `discrepancy.rs`, `discrepancy_resolution.rs`, `expenditure_reconciliation.rs`, `fund_reconciliation.rs`, `revenue_reconciliation.rs`, `stock_flow_reconciliation.rs`, `transfer_reconciliation.rs`, `treasury_reference_reconciliation.rs`, `verification.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
