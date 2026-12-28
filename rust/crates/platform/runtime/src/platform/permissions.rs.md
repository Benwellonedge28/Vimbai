# Ownership

This file owns the permissions contract for Runtime `platform`. Planned Rust target `src/platform/permissions.rs`. See pinned [design](../../RUNTIME-DESIGN.md) at source line 749. This contract does not claim the target is already implemented.

Exact owning design pin: [rust/crates/platform/runtime/RUNTIME-DESIGN.md:749](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/runtime/RUNTIME-DESIGN.md#L749).

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only.

# Invariants

Check actual provider permission and owner policy, not device profile. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

**File-specific invariant:** Platform-permission observations record supplied grade separately from readiness and resource availability. Missing required permission evidence leaves readiness unresolved.

# Integration

```text
Operating-system adapters and host policy
   ↓
permissions
   ↓
Runtime platform ports
```

Enter only through verified scopes. Persist durable intent and resolve approved owner outcomes by original identity; never infer success from message delivery.

# Scalability

No semantic limit is imposed on eligible platform work. Apply policy-controlled admission, resource tokens and explicit continuation/backpressure instead of hidden caps or lost work.

# Determinism

Pin configuration, scopes, owner versions and applicable source clocks. Order by dependency topology, config epoch and stable scoped instance identity. Timing and retries cannot reinterpret an already recorded outcome.

# Resource safety

Use safe Rust. Validate startup before allocating and unwind only actual owned resources in reverse dependency order.

# Errors

Use typed ConfigInvalid / CapabilityMissing / DependencyUnavailable / ScopedOperationDenied outcomes. Do not turn denial, timeout, cancellation or uncertainty into success; preserve durable prior state.

# Serialization

Version the boundary fields `platform_ref`, `capability`, `permission`, `state`. Use exact stable IDs, explicit clock/time units and typed scope. Store references and statuses, never serialized secrets.

# Testing

Apply [D147-A](../../RUNTIME-ACCEPTANCE-147.md#d147-a) (NotRun). Vary dependency qualification while the process lives; do not mark it ready on first successful connection. Exercise the stated invariant and assert exact original operation behavior.

**File-specific proposed acceptance (NotRun):** Toy platform descriptor availability Present and permission grade Unknown yields readiness Unknown, without accessing or changing OS permissions.

Original acceptance trace: `rust/crates/platform/runtime/RUNTIME-ACCEPTANCE-147.md#d147-a`. This is design qualification only; execution and owner acceptance remain NotRun.
