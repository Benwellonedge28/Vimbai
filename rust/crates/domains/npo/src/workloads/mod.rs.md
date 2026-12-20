<!-- Src Workloads module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named workloads module interfaces, including `bulk_beneficiary_import.rs`, `bulk_donation_import.rs`, `bulk_donor_import.rs`, `cancellation_contract.rs`, `federation_reporting_workload.rs`, `fund_reconciliation_workload.rs`, `grant_reporting_workload.rs`, `humanitarian_distribution_workload.rs`, `impact_aggregation_workload.rs`, `partitioning_contract.rs`, `recurring_pledge_workload.rs`, `streaming_contract.rs`, `workload_descriptor.rs`. The pinned owner design declares `src/workloads/mod.rs` at line 2374.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Preserve donor restrictions, beneficiaries and original IDs at migration, and use fresh authority for exports. Export, restore and replay cannot create funds or return revoked grants. Expose the mapped local interfaces: `bulk_beneficiary_import.rs`, `bulk_donation_import.rs`, `bulk_donor_import.rs`, `cancellation_contract.rs`, `federation_reporting_workload.rs`, `fund_reconciliation_workload.rs`, `grant_reporting_workload.rs`, `humanitarian_distribution_workload.rs`, `impact_aggregation_workload.rs`, `partitioning_contract.rs`, `recurring_pledge_workload.rs`, `resource_requirements.rs`, `streaming_contract.rs`, `workload_descriptor.rs`. Merely importing the module performs no persistence, notification or payment. Expose each previously verified child interface only in its declared role: `bulk_beneficiary_import.rs`, `bulk_donation_import.rs`, `bulk_donor_import.rs`, `cancellation_contract.rs`, `federation_reporting_workload.rs`, `fund_reconciliation_workload.rs`, `grant_reporting_workload.rs`, `humanitarian_distribution_workload.rs`, `impact_aggregation_workload.rs`, `partitioning_contract.rs`, `recurring_pledge_workload.rs`, `streaming_contract.rs`, `workload_descriptor.rs`. Importing the group dispatches no work.

# Integration

~~~text
scoped immutable source and approved recovery evidence
   ↓
Src Workloads module boundary
   ↓
authorized export or recovered reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible workloads module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationLinkMismatch`, `StaleWriter`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_record_id`, `operation_id`, `writer_epoch`, `scope_ref`, `resume_cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Equal archive and source counts with one changed restriction fails cutover. A restored device with revoked grant cannot resume exports. In a synthetic composition fixture, import each previously qualified child (`bulk_beneficiary_import.rs`, `bulk_donation_import.rs`, `bulk_donor_import.rs`, `cancellation_contract.rs`, `federation_reporting_workload.rs`, `fund_reconciliation_workload.rs`, `grant_reporting_workload.rs`, `humanitarian_distribution_workload.rs`, `impact_aggregation_workload.rs`, `partitioning_contract.rs`, `recurring_pledge_workload.rs`, `streaming_contract.rs`, `workload_descriptor.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
