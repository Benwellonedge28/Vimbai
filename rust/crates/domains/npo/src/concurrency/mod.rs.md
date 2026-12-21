<!-- Src Concurrency composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src concurrency module surface and declared child composition, including `beneficiary_distribution_guard.rs`, `conflict_classification.rs`, `donation_identity_guard.rs`, `endowment_spending_guard.rs`, `expected_version.rs`, `fund_allocation_guard.rs`, `fund_expenditure_guard.rs`, `operation_identity.rs`, `pledge_fulfilment_guard.rs`, `receipt_number_guard.rs`, `reconciliation_binding.rs`, `restriction_change_guard.rs`. The pinned owner design declares `src/concurrency/mod.rs` at line 2024.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Preserve donor restrictions, beneficiaries and original IDs at migration, and use fresh authority for exports. Export, restore and replay cannot create funds or return revoked grants. Expose the mapped local interfaces: `beneficiary_distribution_guard.rs`, `conflict_classification.rs`, `donation_identity_guard.rs`, `endowment_spending_guard.rs`, `expected_version.rs`, `fund_allocation_guard.rs`, `fund_expenditure_guard.rs`, `grant_drawdown_guard.rs`, `operation_identity.rs`, `pledge_fulfilment_guard.rs`, `receipt_number_guard.rs`, `reconciliation_binding.rs`, `restriction_change_guard.rs`. Merely importing the module performs no persistence, notification or payment. Keep the previously verified interfaces `beneficiary_distribution_guard.rs`, `conflict_classification.rs`, `donation_identity_guard.rs`, `endowment_spending_guard.rs`, `expected_version.rs`, `fund_allocation_guard.rs`, `fund_expenditure_guard.rs`, `operation_identity.rs`, `pledge_fulfilment_guard.rs`, `receipt_number_guard.rs`, `reconciliation_binding.rs`, `restriction_change_guard.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
scoped immutable source and approved recovery evidence
   ↓
Src Concurrency composition boundary
   ↓
authorized export or recovered reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible concurrency module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationLinkMismatch`, `StaleWriter`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_record_id`, `operation_id`, `writer_epoch`, `scope_ref`, `resume_cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Equal archive and source counts with one changed restriction fails cutover. A restored device with revoked grant cannot resume exports. Exercise the composition with the verified neighboring interfaces `beneficiary_distribution_guard.rs`, `conflict_classification.rs`, `donation_identity_guard.rs`, `endowment_spending_guard.rs`, `expected_version.rs`, `fund_allocation_guard.rs`, `fund_expenditure_guard.rs`, `operation_identity.rs`, `pledge_fulfilment_guard.rs`, `receipt_number_guard.rs`, `reconciliation_binding.rs`, `restriction_change_guard.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
