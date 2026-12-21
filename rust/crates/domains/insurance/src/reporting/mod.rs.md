<!-- Src Reporting module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named reporting module interfaces, including `claims_development_report.rs`, `claims_report.rs`, `coverage_report.rs`, `historical_report.rs`, `operational_performance_report.rs`, `outstanding_claims_report.rs`, `policy_register_report.rs`, `portfolio_report.rs`, `premium_report.rs`, `profitability_reference_report.rs`, `reinsurance_report.rs`, `report_request.rs`, `report_scope.rs`, `settlement_report.rs`, `underwriting_report.rs`. The pinned owner design declares `src/reporting/mod.rs` at line 1023.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Independently qualify disclosure, recognition, posting and delivery; prohibit inferred authorization or fabricated compliance status. Expose only mapped local interfaces: `claims_development_report.rs`, `claims_report.rs`, `coverage_report.rs`, `historical_report.rs`, `operational_performance_report.rs`, `outstanding_claims_report.rs`, `policy_register_report.rs`, `portfolio_report.rs`, `premium_report.rs`, `profitability_reference_report.rs`, `reinsurance_report.rs`, `report_request.rs`, `report_scope.rs`, `settlement_report.rs`, `underwriting_report.rs`. Importing the module does not advance a business state. Expose each previously verified child interface only in its declared role: `claims_development_report.rs`, `claims_report.rs`, `coverage_report.rs`, `historical_report.rs`, `operational_performance_report.rs`, `outstanding_claims_report.rs`, `policy_register_report.rs`, `portfolio_report.rs`, `premium_report.rs`, `profitability_reference_report.rs`, `reinsurance_report.rs`, `report_request.rs`, `report_scope.rs`, `settlement_report.rs`, `underwriting_report.rs`. Importing the group dispatches no work.

# Integration

~~~text
authorized business facts and signed-off policy references
   ↓
Src Reporting module boundary
   ↓
scoped reporting and Accounting intake
~~~

# Scalability

No semantic limit is imposed on eligible reporting module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisclosureDenied`, `UnverifiedEffect`, `ApprovalStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `report_edition`, `disclosure_scope`, `approval_ref`, `recognition_candidate_id`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A report is assembled but approval is withheld: it cannot be published or transmitted; a report totals snapshot cannot prove a Ledger Services receipt. In a synthetic composition fixture, import each previously qualified child (`claims_development_report.rs`, `claims_report.rs`, `coverage_report.rs`, `historical_report.rs`, `operational_performance_report.rs`, `outstanding_claims_report.rs`, `policy_register_report.rs`, `portfolio_report.rs`, `premium_report.rs`, `profitability_reference_report.rs`, `reinsurance_report.rs`, `report_request.rs`, `report_scope.rs`, `settlement_report.rs`, `underwriting_report.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
