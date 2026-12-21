<!-- Src Workloads module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named workloads module interfaces, including `bulk_agreement_import.rs`, `bulk_contribution_processing.rs`, `bulk_partner_import.rs`, `cancellation_contract.rs`, `dissolution_workload.rs`, `group_contribution_workload.rs`, `group_cycle_workload.rs`, `historical_reporting_workload.rs`, `partitioning_contract.rs`, `partner_settlement_workload.rs`, `profit_appropriation_workload.rs`, `reconciliation_workload.rs`, `streaming_contract.rs`, `workload_descriptor.rs`. The pinned owner design declares `src/workloads/mod.rs` at line 2507.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Keep original identity and evidence across interruptions; restored state is read-only until fresh authority and crosswalk verification succeed. Expose the mapped local interfaces: `bulk_agreement_import.rs`, `bulk_contribution_processing.rs`, `bulk_partner_import.rs`, `cancellation_contract.rs`, `dissolution_workload.rs`, `group_contribution_workload.rs`, `group_cycle_workload.rs`, `group_payout_workload.rs`, `historical_reporting_workload.rs`, `partitioning_contract.rs`, `partner_settlement_workload.rs`, `profit_appropriation_workload.rs`, `reconciliation_workload.rs`, `resource_requirements.rs`, `streaming_contract.rs`, `workload_descriptor.rs`. Merely importing the module performs no persistence, notification or payment. Expose each previously verified child interface only in its declared role: `bulk_agreement_import.rs`, `bulk_contribution_processing.rs`, `bulk_partner_import.rs`, `cancellation_contract.rs`, `dissolution_workload.rs`, `group_contribution_workload.rs`, `group_cycle_workload.rs`, `historical_reporting_workload.rs`, `partitioning_contract.rs`, `partner_settlement_workload.rs`, `profit_appropriation_workload.rs`, `reconciliation_workload.rs`, `streaming_contract.rs`, `workload_descriptor.rs`. Importing the group dispatches no work.

# Integration

~~~text
versioned legacy records and original operation evidence
   ↓
Src Workloads module boundary
   ↓
storage adapter, recovery and migration review
~~~

# Scalability

No semantic limit is imposed on eligible workloads module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SourceLinkMismatch`, `CommitUnknown`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `target_revision`, `original_operation_id`, `writer_epoch`, `resume_cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Fail after durable contribution application but before reply. A lookup by original operation returns the same result; changing linked partner during cutover blocks migration despite equal totals. In a synthetic composition fixture, import each previously qualified child (`bulk_agreement_import.rs`, `bulk_contribution_processing.rs`, `bulk_partner_import.rs`, `cancellation_contract.rs`, `dissolution_workload.rs`, `group_contribution_workload.rs`, `group_cycle_workload.rs`, `historical_reporting_workload.rs`, `partitioning_contract.rs`, `partner_settlement_workload.rs`, `profit_appropriation_workload.rs`, `reconciliation_workload.rs`, `streaming_contract.rs`, `workload_descriptor.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
