<!-- Src Migration module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named migration module interfaces, including `financial_reconciliation.rs`, `legacy_budget_binding.rs`, `legacy_creditor_transfer.rs`, `legacy_donation.rs`, `legacy_donor.rs`, `legacy_drawdown.rs`, `legacy_equity_transfer.rs`, `legacy_feature_policy.rs`, `legacy_fund.rs`, `legacy_fund_transaction.rs`, `legacy_grant.rs`, `legacy_organisation_binding.rs`, `legacy_pledge.rs`, `legacy_programme.rs`, `legacy_project.rs`, `legacy_receipt.rs`, `legacy_restriction.rs`, `legacy_scale_donation.rs`, `legacy_scale_donor.rs`, `migration_receipt.rs`, `migration_validation.rs`. The pinned owner design declares `src/migration/mod.rs` at line 2313.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Preserve donor restrictions, beneficiaries and original IDs at migration, and use fresh authority for exports. Export, restore and replay cannot create funds or return revoked grants. Expose the mapped local interfaces: `financial_reconciliation.rs`, `legacy_budget_binding.rs`, `legacy_creditor_transfer.rs`, `legacy_donation.rs`, `legacy_donor.rs`, `legacy_drawdown.rs`, `legacy_equity_transfer.rs`, `legacy_feature_policy.rs`, `legacy_fund.rs`, `legacy_fund_transaction.rs`, `legacy_grant.rs`, `legacy_organisation_binding.rs`, `legacy_pledge.rs`, `legacy_programme.rs`, `legacy_project.rs`, `legacy_receipt.rs`, `legacy_restriction.rs`, `legacy_scale_donation.rs`, `legacy_scale_donor.rs`, `migration_receipt.rs`, `migration_validation.rs`. Merely importing the module performs no persistence, notification or payment. Expose each previously verified child interface only in its declared role: `financial_reconciliation.rs`, `legacy_budget_binding.rs`, `legacy_creditor_transfer.rs`, `legacy_donation.rs`, `legacy_donor.rs`, `legacy_drawdown.rs`, `legacy_equity_transfer.rs`, `legacy_feature_policy.rs`, `legacy_fund.rs`, `legacy_fund_transaction.rs`, `legacy_grant.rs`, `legacy_organisation_binding.rs`, `legacy_pledge.rs`, `legacy_programme.rs`, `legacy_project.rs`, `legacy_receipt.rs`, `legacy_restriction.rs`, `legacy_scale_donation.rs`, `legacy_scale_donor.rs`, `migration_receipt.rs`, `migration_validation.rs`. Importing the group dispatches no work.

# Integration

~~~text
scoped immutable source and approved recovery evidence
   ↓
Src Migration module boundary
   ↓
authorized export or recovered reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible migration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationLinkMismatch`, `StaleWriter`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_record_id`, `operation_id`, `writer_epoch`, `scope_ref`, `resume_cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Equal archive and source counts with one changed restriction fails cutover. A restored device with revoked grant cannot resume exports. In a synthetic composition fixture, import each previously qualified child (`financial_reconciliation.rs`, `legacy_budget_binding.rs`, `legacy_creditor_transfer.rs`, `legacy_donation.rs`, `legacy_donor.rs`, `legacy_drawdown.rs`, `legacy_equity_transfer.rs`, `legacy_feature_policy.rs`, `legacy_fund.rs`, `legacy_fund_transaction.rs`, `legacy_grant.rs`, `legacy_organisation_binding.rs`, `legacy_pledge.rs`, `legacy_programme.rs`, `legacy_project.rs`, `legacy_receipt.rs`, `legacy_restriction.rs`, `legacy_scale_donation.rs`, `legacy_scale_donor.rs`, `migration_receipt.rs`, `migration_validation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
