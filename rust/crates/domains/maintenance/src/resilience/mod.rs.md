<!-- Src Resilience composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src resilience module surface and declared child composition, including `connectivity_failure.rs`, `continuity.rs`, `degraded_operation.rs`, `failure_classification.rs`, `interrupted_execution.rs`, `isolation.rs`, `power_interruption.rs`, `retry_eligibility.rs`, `sensor_failure.rs`, `storage_failure_reference.rs`. The pinned owner design declares `src/resilience/mod.rs` at line 3107.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Preserve scoped component identities and accepted inspection outcomes. Resolve original writes without duplicate stock or accounting effects and block cross-link migration. Expose the mapped local interfaces: `connectivity_failure.rs`, `continuity.rs`, `degraded_operation.rs`, `failure_classification.rs`, `financial_authority_failure.rs`, `interrupted_execution.rs`, `isolation.rs`, `power_interruption.rs`, `resource_authority_failure.rs`, `retry_eligibility.rs`, `sensor_failure.rs`, `storage_failure_reference.rs`. Loading a module does not activate permissions or change durable state. Keep the previously verified interfaces `connectivity_failure.rs`, `continuity.rs`, `degraded_operation.rs`, `failure_classification.rs`, `interrupted_execution.rs`, `isolation.rs`, `power_interruption.rs`, `retry_eligibility.rs`, `sensor_failure.rs`, `storage_failure_reference.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
versioned work-order history and verified operation receipts
   ↓
Src Resilience composition boundary
   ↓
scoped migration and restart
~~~

# Scalability

No semantic limit is imposed on eligible resilience module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `CommitUnknown`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_order_id`, `target_order_id`, `original_operation_id`, `asset_scope`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A crash follows durable work-order acceptance. Retrieve original result only; migration with an equally numbered but mismatched asset is refused. Exercise the composition with the verified neighboring interfaces `connectivity_failure.rs`, `continuity.rs`, `degraded_operation.rs`, `failure_classification.rs`, `interrupted_execution.rs`, `isolation.rs`, `power_interruption.rs`, `retry_eligibility.rs`, `sensor_failure.rs`, `storage_failure_reference.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
