<!-- Resource Binding module composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the resource binding module surface contract for Local Runtime `resource_binding`. The pinned owner design declares `src/resource_binding/mod.rs` at line 1573.

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution.

# Invariants

Report exact readiness and false/unknown separately; power and resource pressure use configured budgets, not silent deletion. No live targets or external calls in fixtures. Expose the mapped local interfaces: `device_resource_context.rs`, `memory_pressure_binding.rs`, `processor_availability.rs`, `resource_configuration.rs`, `status.rs`, `storage_pressure_binding.rs`, `thermal_pressure_binding.rs`, `workload_policy_binding.rs`. Loading a module does not activate permissions or change durable state. Verify these unchanged named child design contracts: `device_resource_context.rs`, `memory_pressure_binding.rs`, `processor_availability.rs`, `status.rs`. This composition does not create a new owner or promote a partial result.

# Integration

~~~text
scoped operational observations and synthetic fixtures
   ↓
Resource Binding module composition
   ↓
runtime status and safe verification
~~~

# Scalability

No semantic limit is imposed on eligible resource binding module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DependencyUnknown`, `BudgetExceeded`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `fixture_id`, `dependency_ref`, `status_kind`, `budget_edition`, `observed_at`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. When shutdown begins during pending work, record what reached durable checkpoint and leave remainder resumable; readiness and graceful stop remain distinct. Exercise `device_resource_context.rs`, `memory_pressure_binding.rs`, `processor_availability.rs`, `status.rs` with an isolated module reader: require the same scoped results as the child fixtures and leave unavailable prerequisites incomplete. Import alone causes no source write.
