<!-- Src Recovery interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `compensation_request.rs`, `interrupted_adjustment.rs`, `interrupted_matching.rs`, `interrupted_purchase.rs`, `interrupted_receipt.rs`, `missing_financial_receipt.rs`, `missing_inventory_receipt.rs`, `missing_payable_receipt.rs`, `orphaned_operation.rs`, `projection_rebuild.rs`, `reconciliation_recovery.rs`, `recovery_verification.rs`, `replay_validation.rs`. The pinned owner design declares `src/recovery/mod.rs` at line 2626.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

A supplier bill or receipt already applied is reconciled through original operation, never repeated. Equal totals without supplier linkage are insufficient for migration. Expose the mapped local interfaces: `compensation_request.rs`, `interrupted_adjustment.rs`, `interrupted_matching.rs`, `interrupted_purchase.rs`, `interrupted_receipt.rs`, `missing_financial_receipt.rs`, `missing_inventory_receipt.rs`, `missing_payable_receipt.rs`, `orphaned_operation.rs`, `projection_rebuild.rs`, `reconciliation_recovery.rs`, `recovery_verification.rs`, `replay_validation.rs`. Loading a module does not activate permissions or change durable state. Verify the declared composition of these previously qualified child contracts: `compensation_request.rs`, `interrupted_adjustment.rs`, `interrupted_matching.rs`, `interrupted_purchase.rs`, `interrupted_receipt.rs`, `missing_financial_receipt.rs`, `missing_inventory_receipt.rs`, `missing_payable_receipt.rs`, `orphaned_operation.rs`, `projection_rebuild.rs`, `reconciliation_recovery.rs`, `recovery_verification.rs`, `replay_validation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
scoped purchase revision and original owner receipt
   ↓
Src Recovery interface composition
   ↓
safe restart and cutover
~~~

# Scalability

No semantic limit is imposed on eligible recovery module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `CrosswalkMismatch`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `scope_ref`, `supplier_id`, `posting_receipt_ref`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A lost response after a durable payable causes lookup of original receipt, and the supplier balance is not applied twice. For this module, compare closure over `compensation_request.rs`, `interrupted_adjustment.rs`, `interrupted_matching.rs`, `interrupted_purchase.rs`, `interrupted_receipt.rs`, `missing_financial_receipt.rs`, `missing_inventory_receipt.rs`, `missing_payable_receipt.rs`, `orphaned_operation.rs`, `projection_rebuild.rs`, `reconciliation_recovery.rs`, `recovery_verification.rs`, `replay_validation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
