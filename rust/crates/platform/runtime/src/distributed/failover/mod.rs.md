# Ownership

This file owns the distributed / failover module surface contract for Runtime `distributed/failover`. Planned Rust target `src/distributed/failover/mod.rs`. See pinned [design](../../../RUNTIME-DESIGN.md) at source line 1046. This contract does not claim the target is already implemented.

Exact owning design pin: [rust/crates/platform/runtime/RUNTIME-DESIGN.md:1046](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/runtime/RUNTIME-DESIGN.md#L1046).

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only.

# Invariants

Fence previous authority before promotion; match replica coverage and independently resolve outstanding work. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

**File-specific invariant:** Expose exactly detection.rs, eligibility.rs, workload_reassignment.rs, ownership_transfer.rs, failback.rs, verification.rs child descriptors; previous/postulated holder and transfer/reassignment owner results remain independent; proposed failover cannot establish new authority. Direct owner-local child contracts: `detection.rs.md`, `eligibility.rs.md`, `failback.rs.md`, `ownership_transfer.rs.md`, `verification.rs.md`, `workload_reassignment.rs.md`.

# Integration

```text
Qualified redundant providers and owner receipts
   ↓
distributed / failover module surface
   ↓
Scoped failover
```

Enter only through verified scopes. Persist durable intent and resolve approved owner outcomes by original identity; never infer success from message delivery.

# Scalability

No semantic limit is imposed on eligible distributed/failover work. Apply policy-controlled admission, resource tokens and explicit continuation/backpressure instead of hidden caps or lost work.

# Determinism

Pin configuration, scopes, owner versions and applicable source clocks. Order by approved scope, current fenced epoch and scoped original operation sequence. Timing and retries cannot reinterpret an already recorded outcome.

# Resource safety

Use safe Rust. Keep per-peer resources bounded, check authority and locality at admission/effect, never retry by new identity.

# Errors

Use typed Partitioned / OwnershipStale / LocalityDenied / OutcomeUnknown outcomes. Do not turn denial, timeout, cancellation or uncertainty into success; preserve durable prior state.

# Serialization

Version the boundary fields `provider_ref`, `scope`, `epoch`, `checkpoint`, `status`. Use exact stable IDs, explicit clock/time units and typed scope. Store references and statuses, never serialized secrets.

# Testing

Apply [D147-E](../../../RUNTIME-ACCEPTANCE-147.md#d147-e) (NotRun). Fence losing epoch and isolate network acknowledgement, provider availability and actual commit. Exercise the stated invariant and assert exact original operation behavior.

**File-specific proposed acceptance (NotRun):** Inspect toy failover catalogue with owner transfer Proposed and reassign result Unknown. Preserve all descriptors and no authority transfer, no worker activation.

Original acceptance trace: `rust/crates/platform/runtime/RUNTIME-ACCEPTANCE-147.md#d147-e`. This is design qualification only; execution and owner acceptance remain NotRun.
