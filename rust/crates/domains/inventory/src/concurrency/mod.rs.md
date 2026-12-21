<!-- Src Concurrency composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src concurrency module surface and declared child composition, including `batch_allocation_conflict.rs`, `concurrency_verification.rs`, `conditional_update.rs`, `fencing_binding.rs`, `movement_conflict.rs`, `ownership_conflict.rs`, `reservation_conflict.rs`, `stock_position_conflict.rs`. The pinned owner design declares `src/concurrency/mod.rs` at line 2838.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Integrate scoped revision and durable inventory receipt. Unknown outcomes resolve by original operation and unchanged payload. Offline or restored snapshots remain provisional until current writer authority, evidence and expected revisions qualify. Use bounded native concurrency and explicit backlog status. Expose these mapped children: `batch_allocation_conflict.rs`, `concurrency_verification.rs`, `conditional_update.rs`, `cost_layer_conflict.rs`, `count_conflict.rs`, `expected_revision.rs`, `fencing_binding.rs`, `movement_conflict.rs`, `ownership_conflict.rs`, `reservation_conflict.rs`, `serial_assignment_conflict.rs`, `stock_position_conflict.rs`. Module load is inert and cannot alter stock, offer or approval. Keep the previously verified interfaces `batch_allocation_conflict.rs`, `concurrency_verification.rs`, `conditional_update.rs`, `fencing_binding.rs`, `movement_conflict.rs`, `ownership_conflict.rs`, `reservation_conflict.rs`, `stock_position_conflict.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
original scoped stock operation and durable source evidence
   ↓
Src Concurrency composition boundary
   ↓
recoverable stock state and checkpoint
~~~

# Scalability

No semantic limit is imposed on eligible concurrency module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `StaleFence`, `RevisionConflict`, `ScopeRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OriginalOperationId`, `Scope`, `ExpectedRevision`, `Fence`, `OwnerCommitReceipt`, `MovementSequence`, `Watermark`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Inventory movement commits, reply is lost, and the client retries. Lookup yields one immutable movement and one exact quantity effect; changed payload conflicts instead of applying again. Exercise the composition with the verified neighboring interfaces `batch_allocation_conflict.rs`, `concurrency_verification.rs`, `conditional_update.rs`, `fencing_binding.rs`, `movement_conflict.rs`, `ownership_conflict.rs`, `reservation_conflict.rs`, `stock_position_conflict.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
