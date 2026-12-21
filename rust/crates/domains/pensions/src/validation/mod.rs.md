<!-- Src Validation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named validation module interfaces, including `beneficiary_validation.rs`, `benefit_validation.rs`, `consistency_validation.rs`, `contribution_validation.rs`, `currency_validation.rs`, `entitlement_validation.rs`, `funding_validation.rs`, `jurisdiction_validation.rs`, `membership_validation.rs`, `reference_validation.rs`, `rule_validation.rs`, `scheme_validation.rs`, `service_validation.rs`, `settlement_validation.rs`, `temporal_validation.rs`, `transfer_validation.rs`, `validation_report.rs`, `valuation_validation.rs`, `vesting_validation.rs`, `withdrawal_validation.rs`. The pinned owner design declares `src/validation/mod.rs` at line 2317.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Recheck approved recipient, period and content version at issue and delivery; projections and verified statement facts remain labeled. Expose only mapped local interfaces: `beneficiary_validation.rs`, `benefit_validation.rs`, `consistency_validation.rs`, `contribution_validation.rs`, `currency_validation.rs`, `entitlement_validation.rs`, `funding_validation.rs`, `jurisdiction_validation.rs`, `membership_validation.rs`, `reference_validation.rs`, `rule_validation.rs`, `scheme_validation.rs`, `service_validation.rs`, `settlement_validation.rs`, `temporal_validation.rs`, `transfer_validation.rs`, `validation_report.rs`, `valuation_validation.rs`, `vesting_validation.rs`, `withdrawal_validation.rs`. Importing the module does not advance a business state. Expose each previously verified child interface only in its declared role: `beneficiary_validation.rs`, `benefit_validation.rs`, `consistency_validation.rs`, `contribution_validation.rs`, `currency_validation.rs`, `entitlement_validation.rs`, `funding_validation.rs`, `jurisdiction_validation.rs`, `membership_validation.rs`, `reference_validation.rs`, `rule_validation.rs`, `scheme_validation.rs`, `service_validation.rs`, `settlement_validation.rs`, `temporal_validation.rs`, `transfer_validation.rs`, `validation_report.rs`, `valuation_validation.rs`, `vesting_validation.rs`, `withdrawal_validation.rs`. Importing the group dispatches no work.

# Integration

~~~text
scoped member and scheme records
   ↓
Src Validation module boundary
   ↓
authorized statement review and delivery
~~~

# Scalability

No semantic limit is imposed on eligible validation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisclosureDenied`, `EditionChanged`, `DeliveryUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `report_revision`, `access_decision_ref`, `approval_ref`, `delivery_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A beneficiary was authorized at report generation but is revoked before delivery; do not disclose report bytes or metadata, and retain the original review evidence. In a synthetic composition fixture, import each previously qualified child (`beneficiary_validation.rs`, `benefit_validation.rs`, `consistency_validation.rs`, `contribution_validation.rs`, `currency_validation.rs`, `entitlement_validation.rs`, `funding_validation.rs`, `jurisdiction_validation.rs`, `membership_validation.rs`, `reference_validation.rs`, `rule_validation.rs`, `scheme_validation.rs`, `service_validation.rs`, `settlement_validation.rs`, `temporal_validation.rs`, `transfer_validation.rs`, `validation_report.rs`, `valuation_validation.rs`, `vesting_validation.rs`, `withdrawal_validation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
