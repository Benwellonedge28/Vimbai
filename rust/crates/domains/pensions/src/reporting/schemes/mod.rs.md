<!-- Src Reporting Schemes module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named schemes module interfaces, including `administrative_expenses.rs`, `asset_summary.rs`, `benefit_summary.rs`, `contribution_summary.rs`, `funding_report.rs`, `liquidity_summary.rs`, `membership_statistics.rs`, `obligation_summary.rs`, `operational_performance.rs`. The pinned owner design declares `src/reporting/schemes/mod.rs` at line 1786.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Recheck approved recipient, period and content version at issue and delivery; projections and verified statement facts remain labeled. Expose only mapped local interfaces: `administrative_expenses.rs`, `asset_summary.rs`, `benefit_summary.rs`, `contribution_summary.rs`, `funding_report.rs`, `liquidity_summary.rs`, `membership_statistics.rs`, `obligation_summary.rs`, `operational_performance.rs`. Importing the module does not advance a business state. Expose each previously verified child interface only in its declared role: `administrative_expenses.rs`, `asset_summary.rs`, `benefit_summary.rs`, `contribution_summary.rs`, `funding_report.rs`, `liquidity_summary.rs`, `membership_statistics.rs`, `obligation_summary.rs`, `operational_performance.rs`. Importing the group dispatches no work.

# Integration

~~~text
scoped member and scheme records
   ↓
Src Reporting Schemes module boundary
   ↓
authorized statement review and delivery
~~~

# Scalability

No semantic limit is imposed on eligible reporting / schemes module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisclosureDenied`, `EditionChanged`, `DeliveryUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `report_revision`, `access_decision_ref`, `approval_ref`, `delivery_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A beneficiary was authorized at report generation but is revoked before delivery; do not disclose report bytes or metadata, and retain the original review evidence. In a synthetic composition fixture, import each previously qualified child (`administrative_expenses.rs`, `asset_summary.rs`, `benefit_summary.rs`, `contribution_summary.rs`, `funding_report.rs`, `liquidity_summary.rs`, `membership_statistics.rs`, `obligation_summary.rs`, `operational_performance.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
