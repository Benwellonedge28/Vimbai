# Ownership

This file owns the distributed / partitioning module surface contract for Runtime `distributed/partitioning`. Planned Rust target `src/distributed/partitioning/mod.rs`. See pinned [design](../../../RUNTIME-DESIGN.md) at source line 987. This contract does not claim the target is already implemented.

Exact owning design pin: [rust/crates/platform/runtime/RUNTIME-DESIGN.md:987](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/runtime/RUNTIME-DESIGN.md#L987).

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only.

# Invariants

Use stable workload/tenant partition and explicit transfer/fencing; repartition is not changed authority without qualifiers. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

**File-specific invariant:** Expose exactly workload_partition.rs, organisation_partition.rs, book_partition.rs, assignment.rs, rebalancing.rs child descriptors; placement and rebalancing descriptors preserve proposed and owner-applied revisions separately, catalogue cannot move or allocate data. Direct owner-local child contracts: `assignment.rs.md`, `book_partition.rs.md`, `organisation_partition.rs.md`, `rebalancing.rs.md`, `workload_partition.rs.md`.

# Integration

```text
Qualified workloads and scope key owners
   ↓
distributed / partitioning module surface
   ↓
Placement partitions
```

Enter only through verified scopes. Persist durable intent and resolve approved owner outcomes by original identity; never infer success from message delivery.

# Scalability

No semantic limit is imposed on eligible distributed/partitioning work. Apply policy-controlled admission, resource tokens and explicit continuation/backpressure instead of hidden caps or lost work.

# Determinism

Pin configuration, scopes, owner versions and applicable source clocks. Order by approved scope, current fenced epoch and scoped original operation sequence. Timing and retries cannot reinterpret an already recorded outcome.

# Resource safety

Use safe Rust. Keep per-peer resources bounded, check authority and locality at admission/effect, never retry by new identity.

# Errors

Use typed Partitioned / OwnershipStale / LocalityDenied / OutcomeUnknown outcomes. Do not turn denial, timeout, cancellation or uncertainty into success; preserve durable prior state.

# Serialization

Version the boundary fields `partition_ref`, `scope`, `owner_epoch`, `state`. Use exact stable IDs, explicit clock/time units and typed scope. Store references and statuses, never serialized secrets.

# Testing

Apply [D147-E](../../../RUNTIME-ACCEPTANCE-147.md#d147-e) (NotRun). Fence losing epoch and isolate network acknowledgement, provider availability and actual commit. Exercise the stated invariant and assert exact original operation behavior.

**File-specific proposed acceptance (NotRun):** Inspect toy partition catalogue with proposal R2 and owner applied status Unknown, retain all entries and pending proposal without moving work.

Original acceptance trace: `rust/crates/platform/runtime/RUNTIME-ACCEPTANCE-147.md#d147-e`. This is design qualification only; execution and owner acceptance remain NotRun.
