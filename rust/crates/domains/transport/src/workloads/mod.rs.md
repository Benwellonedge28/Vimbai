<!-- Src Workloads module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named workloads module interfaces, including `backpressure_binding.rs`, `bulk_operation.rs`, `dispatch_workload.rs`, `fleet_workload.rs`, `reservation_workload.rs`, `resource_budget_binding.rs`, `streaming_binding.rs`, `ticketing_workload.rs`, `workload_context.rs`, `workload_verification.rs`. The pinned owner design declares `src/workloads/mod.rs` at line 2969.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Export stable approved interfaces for `backpressure_binding.rs`, `bulk_operation.rs`, `dispatch_workload.rs`, `fleet_workload.rs`, `reservation_workload.rs`, `resource_budget_binding.rs`, `streaming_binding.rs`, `telemetry_workload.rs`, `ticketing_workload.rs`, `workload_context.rs`, `workload_verification.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Expose each previously verified child interface only in its declared role: `backpressure_binding.rs`, `bulk_operation.rs`, `dispatch_workload.rs`, `fleet_workload.rs`, `reservation_workload.rs`, `resource_budget_binding.rs`, `streaming_binding.rs`, `ticketing_workload.rs`, `workload_context.rs`, `workload_verification.rs`. Importing the group dispatches no work.

# Integration

~~~text
authorized scheduling and resumable job parameters
   ↓
Src Workloads module boundary
   ↓
scoped worker and receipt handlers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by scope, durable checkpoint and committed item outcome. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for job, resource budget, stable operation IDs, cursor and effective fence. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Bulk or streaming interruption. Process batch with one accepted, one rejected and one unknown item; cancel and resume by original item IDs. Do not replay accepted item or mark batch complete while unresolved. Apply bounded outstanding work without adding a business record limit. In a synthetic composition fixture, import each previously qualified child (`backpressure_binding.rs`, `bulk_operation.rs`, `dispatch_workload.rs`, `fleet_workload.rs`, `reservation_workload.rs`, `resource_budget_binding.rs`, `streaming_binding.rs`, `ticketing_workload.rs`, `workload_context.rs`, `workload_verification.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
