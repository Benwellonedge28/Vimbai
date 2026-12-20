<!-- Src Resilience composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src resilience module surface and declared child composition, including `accounting_failure.rs`, `connectivity_failure.rs`, `continuity.rs`, `degraded_operation.rs`, `document_failure.rs`, `failure_classification.rs`, `incomplete_operation.rs`, `inventory_failure.rs`, `isolation.rs`, `payable_failure.rs`, `power_interruption.rs`, `retry_eligibility.rs`. The pinned owner design declares `src/resilience/mod.rs` at line 2603.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

A supplier bill or receipt already applied is reconciled through original operation, never repeated. Equal totals without supplier linkage are insufficient for migration. Expose the mapped local interfaces: `accounting_failure.rs`, `connectivity_failure.rs`, `continuity.rs`, `degraded_operation.rs`, `document_failure.rs`, `failure_classification.rs`, `incomplete_operation.rs`, `inventory_failure.rs`, `isolation.rs`, `payable_failure.rs`, `power_interruption.rs`, `retry_eligibility.rs`. Loading a module does not activate permissions or change durable state. Keep the previously verified interfaces `accounting_failure.rs`, `connectivity_failure.rs`, `continuity.rs`, `degraded_operation.rs`, `document_failure.rs`, `failure_classification.rs`, `incomplete_operation.rs`, `inventory_failure.rs`, `isolation.rs`, `payable_failure.rs`, `power_interruption.rs`, `retry_eligibility.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
scoped purchase revision and original owner receipt
   ↓
Src Resilience composition boundary
   ↓
safe restart and cutover
~~~

# Scalability

No semantic limit is imposed on eligible resilience module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `CrosswalkMismatch`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `scope_ref`, `supplier_id`, `posting_receipt_ref`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A lost response after a durable payable causes lookup of original receipt, and the supplier balance is not applied twice. Exercise the composition with the verified neighboring interfaces `accounting_failure.rs`, `connectivity_failure.rs`, `continuity.rs`, `degraded_operation.rs`, `document_failure.rs`, `failure_classification.rs`, `incomplete_operation.rs`, `inventory_failure.rs`, `isolation.rs`, `payable_failure.rs`, `power_interruption.rs`, `retry_eligibility.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
