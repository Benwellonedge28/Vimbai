# Ownership

This file owns the distributed binding module surface contract for Integrations `distributed_binding`. The planned target `src/distributed_binding/mod.rs` appears in the [pinned master](../../INTEGRATIONS-DESIGN.md) at source line 1916.

Exact owning design pin: [rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md:1916](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md#L1916).

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines.

# Invariants

Resume missing ranges without replaying confirmed rows. Verify mapping and ordered durable checkpoint before activation; restored data is not write authority. Expose the mapped local interfaces: `connector_placement_requirements.rs`, `distributed_checkpoint_binding.rs`, `distributed_recovery_binding.rs`, `failover_binding.rs`, `fencing_binding.rs`, `lease_binding.rs`, `partition_binding.rs`, `worker_ownership_binding.rs`. Importing does not call a provider, dispatch delivery or apply effects.

**File-specific invariant:** Distributed integration facade names owner-local placement, partition, work record and recovery descriptors; importing it launches no workers and transfers no data. Direct owner-local child contracts: `connector_placement_requirements.rs.md`, `distributed_checkpoint_binding.rs.md`, `distributed_recovery_binding.rs.md`, `failover_binding.rs.md`, `fencing_binding.rs.md`, `lease_binding.rs.md`, `partition_binding.rs.md`, `worker_ownership_binding.rs.md`.

# Integration

```text
scoped transfer cursor and durable checkpoint
   ↓
distributed binding module surface
   ↓
same-scope resume and migration review
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible distributed binding module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RangeMissing`, `CursorStale`, `MigrationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `stream_id`, `chunk_range`, `checkpoint_revision`, `scope_ref`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [I04](../../INTEGRATIONS-ACCEPTANCE-169.md#i04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Mock placement descriptor refers to partition P and recovery report refers to P2; view shows distinct partitions and no completed distributed result.

Original acceptance trace: `rust/crates/platform/integrations/INTEGRATIONS-ACCEPTANCE-169.md#i04`. This is design qualification only; execution and owner acceptance remain NotRun.
