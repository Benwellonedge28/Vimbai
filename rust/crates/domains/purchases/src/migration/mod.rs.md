<!-- Src Migration module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named migration module interfaces, including `accounting_document_mapping.rs`, `creditor_transaction_reference_mapping.rs`, `duplicate_detection.rs`, `historical_identity_mapping.rs`, `legacy_adjustment_mapping.rs`, `legacy_invoice_mapping.rs`, `legacy_purchase_mapping.rs`, `legacy_receipt_mapping.rs`, `legacy_return_mapping.rs`, `legacy_supplier_mapping.rs`, `migration_validation.rs`, `reconciliation.rs`, `source_mapping.rs`. The pinned owner design declares `src/migration/mod.rs` at line 2765.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

A supplier bill or receipt already applied is reconciled through original operation, never repeated. Equal totals without supplier linkage are insufficient for migration. Expose the mapped local interfaces: `accounting_document_mapping.rs`, `creditor_transaction_reference_mapping.rs`, `duplicate_detection.rs`, `historical_identity_mapping.rs`, `legacy_adjustment_mapping.rs`, `legacy_invoice_mapping.rs`, `legacy_purchase_mapping.rs`, `legacy_receipt_mapping.rs`, `legacy_return_mapping.rs`, `legacy_supplier_mapping.rs`, `migration_validation.rs`, `reconciliation.rs`, `source_mapping.rs`. Loading a module does not activate permissions or change durable state. Expose each previously verified child interface only in its declared role: `accounting_document_mapping.rs`, `creditor_transaction_reference_mapping.rs`, `duplicate_detection.rs`, `historical_identity_mapping.rs`, `legacy_adjustment_mapping.rs`, `legacy_invoice_mapping.rs`, `legacy_purchase_mapping.rs`, `legacy_receipt_mapping.rs`, `legacy_return_mapping.rs`, `legacy_supplier_mapping.rs`, `migration_validation.rs`, `reconciliation.rs`, `source_mapping.rs`. Importing the group dispatches no work.

# Integration

~~~text
scoped purchase revision and original owner receipt
   ↓
Src Migration module boundary
   ↓
safe restart and cutover
~~~

# Scalability

No semantic limit is imposed on eligible migration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `CrosswalkMismatch`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `scope_ref`, `supplier_id`, `posting_receipt_ref`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A lost response after a durable payable causes lookup of original receipt, and the supplier balance is not applied twice. In a synthetic composition fixture, import each previously qualified child (`accounting_document_mapping.rs`, `creditor_transaction_reference_mapping.rs`, `duplicate_detection.rs`, `historical_identity_mapping.rs`, `legacy_adjustment_mapping.rs`, `legacy_invoice_mapping.rs`, `legacy_purchase_mapping.rs`, `legacy_receipt_mapping.rs`, `legacy_return_mapping.rs`, `legacy_supplier_mapping.rs`, `migration_validation.rs`, `reconciliation.rs`, `source_mapping.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
