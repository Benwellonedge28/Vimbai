# Ownership

This file owns the distributed / membership module surface contract for Runtime `distributed/membership`. Planned Rust target `src/distributed/membership/mod.rs`. See pinned [design](../../../RUNTIME-DESIGN.md) at source line 948. This contract does not claim the target is already implemented.

Exact owning design pin: [rust/crates/platform/runtime/RUNTIME-DESIGN.md:948](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/runtime/RUNTIME-DESIGN.md#L948).

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only.

# Invariants

Track approved node lifecycle and epoch separately from connectivity or user membership. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

**File-specific invariant:** Expose exactly registry_binding.rs, admission.rs, departure.rs, heartbeat.rs, health.rs, failure_detection.rs child descriptors; admission, membership, and node observations remain distinct; unknown required owner grade cannot create membership. Direct owner-local child contracts: `admission.rs.md`, `departure.rs.md`, `failure_detection.rs.md`, `health.rs.md`, `heartbeat.rs.md`, `registry_binding.rs.md`.

# Integration

```text
Authorized owned cluster membership provider
   ↓
distributed / membership module surface
   ↓
Node admission
```

Enter only through verified scopes. Persist durable intent and resolve approved owner outcomes by original identity; never infer success from message delivery.

# Scalability

No semantic limit is imposed on eligible distributed/membership work. Apply policy-controlled admission, resource tokens and explicit continuation/backpressure instead of hidden caps or lost work.

# Determinism

Pin configuration, scopes, owner versions and applicable source clocks. Order by approved scope, current fenced epoch and scoped original operation sequence. Timing and retries cannot reinterpret an already recorded outcome.

# Resource safety

Use safe Rust. Keep per-peer resources bounded, check authority and locality at admission/effect, never retry by new identity.

# Errors

Use typed Partitioned / OwnershipStale / LocalityDenied / OutcomeUnknown outcomes. Do not turn denial, timeout, cancellation or uncertainty into success; preserve durable prior state.

# Serialization

Version the boundary fields `node_ref`, `cluster_ref`, `epoch`, `membership_status`. Use exact stable IDs, explicit clock/time units and typed scope. Store references and statuses, never serialized secrets.

# Testing

Apply [D147-E](../../../RUNTIME-ACCEPTANCE-147.md#d147-e) (NotRun). Fence losing epoch and isolate network acknowledgement, provider availability and actual commit. Exercise the stated invariant and assert exact original operation behavior.

**File-specific proposed acceptance (NotRun):** Inspect toy membership catalogue with admission Requested, owner status Unknown, preserve all descriptors and provisional status without changing membership.

Original acceptance trace: `rust/crates/platform/runtime/RUNTIME-ACCEPTANCE-147.md#d147-e`. This is design qualification only; execution and owner acceptance remain NotRun.
