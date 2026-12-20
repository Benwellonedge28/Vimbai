<!-- Src Integration Reporting module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named reporting module interfaces, including `appropriation_report.rs`, `budget_actual_comparison.rs`, `budget_report_request.rs`, `budget_summary_dataset.rs`, `forecast_report.rs`, `report_snapshot_reference.rs`, `scenario_comparison_report.rs`. The pinned owner design declares `src/integration/reporting/mod.rs` at line 2420.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Approval, current grant, consumption and financial posting are separate checks. Evidence refers to an exact scoped source revision. A workflow status or valid checksum does not certify actuals, payout or compliance. Reporting owns edition approval, publication and delivery; forecasts should be labelled. Expose declared child interfaces: `appropriation_report.rs`, `budget_actual_comparison.rs`, `budget_report_request.rs`, `budget_summary_dataset.rs`, `forecast_report.rs`, `report_snapshot_reference.rs`, `scenario_comparison_report.rs`. Importing them does not authorize a mutation. Expose each previously verified child interface only in its declared role: `appropriation_report.rs`, `budget_actual_comparison.rs`, `budget_report_request.rs`, `budget_summary_dataset.rs`, `forecast_report.rs`, `report_snapshot_reference.rs`, `scenario_comparison_report.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved scope, policy and source results
   ↓
Src Integration Reporting module boundary
   ↓
budget/actual datasets and evidence status
~~~

# Scalability

No semantic limit is imposed on eligible integration / reporting module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalStale`, `OwnerEvidenceMissing`, `ReceiptMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DecisionRef`, `PolicyEdition`, `Scope`, `SourceRef`, `CommandRevision`, `ReceiptKind`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Approve budget edition R1, then change an amount under R2. R1 cannot admit R2, and the existing Accounting statement is unchanged. In a synthetic composition fixture, import each previously qualified child (`appropriation_report.rs`, `budget_actual_comparison.rs`, `budget_report_request.rs`, `budget_summary_dataset.rs`, `forecast_report.rs`, `report_snapshot_reference.rs`, `scenario_comparison_report.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
