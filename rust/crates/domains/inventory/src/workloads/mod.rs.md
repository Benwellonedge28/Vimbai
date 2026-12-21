<!-- Src Workloads module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named workloads module interfaces, including `backpressure_binding.rs`, `bulk_operation.rs`, `counting_workload.rs`, `picking_workload.rs`, `receiving_workload.rs`, `reservation_workload.rs`, `resource_budget_binding.rs`, `stock_movement_workload.rs`, `streaming_binding.rs`, `telemetry_workload.rs`, `valuation_workload.rs`, `workload_context.rs`, `workload_verification.rs`. The pinned owner design declares `src/workloads/mod.rs` at line 3321.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Integrate scoped revision and durable inventory receipt. Unknown outcomes resolve by original operation and unchanged payload. Offline or restored snapshots remain provisional until current writer authority, evidence and expected revisions qualify. Use bounded native concurrency and explicit backlog status. Expose these mapped children: `backpressure_binding.rs`, `bulk_operation.rs`, `counting_workload.rs`, `picking_workload.rs`, `receiving_workload.rs`, `reservation_workload.rs`, `resource_budget_binding.rs`, `stock_movement_workload.rs`, `streaming_binding.rs`, `telemetry_workload.rs`, `valuation_workload.rs`, `workload_context.rs`, `workload_verification.rs`. Module load is inert and cannot alter stock, offer or approval. Expose each previously verified child interface only in its declared role: `backpressure_binding.rs`, `bulk_operation.rs`, `counting_workload.rs`, `picking_workload.rs`, `receiving_workload.rs`, `reservation_workload.rs`, `resource_budget_binding.rs`, `stock_movement_workload.rs`, `streaming_binding.rs`, `telemetry_workload.rs`, `valuation_workload.rs`, `workload_context.rs`, `workload_verification.rs`. Importing the group dispatches no work.

# Integration

~~~text
original scoped stock operation and durable source evidence
   ↓
Src Workloads module boundary
   ↓
recoverable stock state and checkpoint
~~~

# Scalability

No semantic limit is imposed on eligible workloads module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `StaleFence`, `RevisionConflict`, `ScopeRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OriginalOperationId`, `Scope`, `ExpectedRevision`, `Fence`, `OwnerCommitReceipt`, `MovementSequence`, `Watermark`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Inventory movement commits, reply is lost, and the client retries. Lookup yields one immutable movement and one exact quantity effect; changed payload conflicts instead of applying again. In a synthetic composition fixture, import each previously qualified child (`backpressure_binding.rs`, `bulk_operation.rs`, `counting_workload.rs`, `picking_workload.rs`, `receiving_workload.rs`, `reservation_workload.rs`, `resource_budget_binding.rs`, `stock_movement_workload.rs`, `streaming_binding.rs`, `telemetry_workload.rs`, `valuation_workload.rs`, `workload_context.rs`, `workload_verification.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
