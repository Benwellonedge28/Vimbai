<!-- Src Recovery interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `compensation_request.rs`, `interrupted_component_change.rs`, `interrupted_inspection.rs`, `interrupted_labour_record.rs`, `interrupted_material_issue.rs`, `interrupted_work_order.rs`, `missing_costing_receipt.rs`, `missing_financial_receipt.rs`, `missing_inventory_receipt.rs`, `orphaned_operation.rs`, `projection_rebuild.rs`, `reconciliation_recovery.rs`, `recovery_verification.rs`, `replay_validation.rs`, `unresolved_release_operation.rs`. The pinned owner design declares `src/recovery/mod.rs` at line 3126.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Preserve scoped component identities and accepted inspection outcomes. Resolve original writes without duplicate stock or accounting effects and block cross-link migration. Expose the mapped local interfaces: `compensation_request.rs`, `interrupted_component_change.rs`, `interrupted_inspection.rs`, `interrupted_labour_record.rs`, `interrupted_material_issue.rs`, `interrupted_work_order.rs`, `missing_costing_receipt.rs`, `missing_financial_receipt.rs`, `missing_inventory_receipt.rs`, `orphaned_operation.rs`, `projection_rebuild.rs`, `reconciliation_recovery.rs`, `recovery_verification.rs`, `replay_validation.rs`, `unresolved_release_operation.rs`. Loading a module does not activate permissions or change durable state. Verify the declared composition of these previously qualified child contracts: `compensation_request.rs`, `interrupted_component_change.rs`, `interrupted_inspection.rs`, `interrupted_labour_record.rs`, `interrupted_material_issue.rs`, `interrupted_work_order.rs`, `missing_costing_receipt.rs`, `missing_financial_receipt.rs`, `missing_inventory_receipt.rs`, `orphaned_operation.rs`, `projection_rebuild.rs`, `reconciliation_recovery.rs`, `recovery_verification.rs`, `replay_validation.rs`, `unresolved_release_operation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
versioned work-order history and verified operation receipts
   ↓
Src Recovery interface composition
   ↓
scoped migration and restart
~~~

# Scalability

No semantic limit is imposed on eligible recovery module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `CommitUnknown`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_order_id`, `target_order_id`, `original_operation_id`, `asset_scope`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A crash follows durable work-order acceptance. Retrieve original result only; migration with an equally numbered but mismatched asset is refused. For this module, compare closure over `compensation_request.rs`, `interrupted_component_change.rs`, `interrupted_inspection.rs`, `interrupted_labour_record.rs`, `interrupted_material_issue.rs`, `interrupted_work_order.rs`, `missing_costing_receipt.rs`, `missing_financial_receipt.rs`, `missing_inventory_receipt.rs`, `orphaned_operation.rs`, `projection_rebuild.rs`, `reconciliation_recovery.rs`, `recovery_verification.rs`, `replay_validation.rs`, `unresolved_release_operation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
