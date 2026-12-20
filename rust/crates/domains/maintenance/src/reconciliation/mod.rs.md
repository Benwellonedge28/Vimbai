<!-- Src Reconciliation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named reconciliation module interfaces, including `accounting_reconciliation.rs`, `asset_reconciliation.rs`, `configuration_reconciliation.rs`, `contractor_reconciliation.rs`, `costing_reconciliation.rs`, `discrepancy.rs`, `inventory_reconciliation.rs`, `labour_reconciliation.rs`, `material_reconciliation.rs`, `purchase_reconciliation.rs`, `release_reconciliation.rs`, `resolution.rs`, `task_reconciliation.rs`, `tool_reconciliation.rs`, `verification.rs`, `work_order_reconciliation.rs`. The pinned owner design declares `src/reconciliation/mod.rs` at line 2703.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Preserve scoped component identities and accepted inspection outcomes. Resolve original writes without duplicate stock or accounting effects and block cross-link migration. Expose the mapped local interfaces: `accounting_reconciliation.rs`, `asset_reconciliation.rs`, `configuration_reconciliation.rs`, `contractor_reconciliation.rs`, `costing_reconciliation.rs`, `discrepancy.rs`, `inventory_reconciliation.rs`, `labour_reconciliation.rs`, `material_reconciliation.rs`, `purchase_reconciliation.rs`, `release_reconciliation.rs`, `resolution.rs`, `task_reconciliation.rs`, `tool_reconciliation.rs`, `verification.rs`, `work_order_reconciliation.rs`. Loading a module does not activate permissions or change durable state. Expose each previously verified child interface only in its declared role: `accounting_reconciliation.rs`, `asset_reconciliation.rs`, `configuration_reconciliation.rs`, `contractor_reconciliation.rs`, `costing_reconciliation.rs`, `discrepancy.rs`, `inventory_reconciliation.rs`, `labour_reconciliation.rs`, `material_reconciliation.rs`, `purchase_reconciliation.rs`, `release_reconciliation.rs`, `resolution.rs`, `task_reconciliation.rs`, `tool_reconciliation.rs`, `verification.rs`, `work_order_reconciliation.rs`. Importing the group dispatches no work.

# Integration

~~~text
versioned work-order history and verified operation receipts
   ↓
Src Reconciliation module boundary
   ↓
scoped migration and restart
~~~

# Scalability

No semantic limit is imposed on eligible reconciliation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `CommitUnknown`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_order_id`, `target_order_id`, `original_operation_id`, `asset_scope`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A crash follows durable work-order acceptance. Retrieve original result only; migration with an equally numbered but mismatched asset is refused. In a synthetic composition fixture, import each previously qualified child (`accounting_reconciliation.rs`, `asset_reconciliation.rs`, `configuration_reconciliation.rs`, `contractor_reconciliation.rs`, `costing_reconciliation.rs`, `discrepancy.rs`, `inventory_reconciliation.rs`, `labour_reconciliation.rs`, `material_reconciliation.rs`, `purchase_reconciliation.rs`, `release_reconciliation.rs`, `resolution.rs`, `task_reconciliation.rs`, `tool_reconciliation.rs`, `verification.rs`, `work_order_reconciliation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
