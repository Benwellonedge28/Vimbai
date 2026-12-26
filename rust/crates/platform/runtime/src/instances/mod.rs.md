# Ownership

This file owns the instances module surface contract for Runtime `instances`. Planned Rust target `src/instances/mod.rs`. See pinned [design](../../RUNTIME-DESIGN.md) at source line 378. This contract does not claim the target is already implemented.

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only.

# Invariants

Compose these declared local contracts: `builder`, `identity`, `isolation`, `lifecycle_binding`, `ownership_validation`, `registry`, `shared_resources`. Module initialization must never be treated as authorization or successful domain execution. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

# Integration

```text
Authorized host and configuration
   ↓
instances module surface
   ↓
Runtime instance lifecycle
```

Enter only through verified scopes. Persist durable intent and resolve approved owner outcomes by original identity; never infer success from message delivery.

# Scalability

No semantic limit is imposed on eligible instances work. Apply policy-controlled admission, resource tokens and explicit continuation/backpressure instead of hidden caps or lost work.

# Determinism

Pin configuration, scopes, owner versions and applicable source clocks. Order by dependency topology, config epoch and stable scoped instance identity. Timing and retries cannot reinterpret an already recorded outcome.

# Resource safety

Use safe Rust. Validate startup before allocating and unwind only actual owned resources in reverse dependency order.

# Errors

Use typed ConfigInvalid / CapabilityMissing / DependencyUnavailable / ScopedOperationDenied outcomes. Do not turn denial, timeout, cancellation or uncertainty into success; preserve durable prior state.

# Serialization

Version the boundary fields `instance_ref`, `scope`, `profile_rev`, `state`. Use exact stable IDs, explicit clock/time units and typed scope. Store references and statuses, never serialized secrets.

# Testing

Apply [D147-A](../../RUNTIME-ACCEPTANCE-147.md#d147-a) (NotRun). Vary dependency qualification while the process lives; do not mark it ready on first successful connection. Exercise the stated invariant and assert exact original operation behavior.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/runtime/RUNTIME-DESIGN.md#L378) declares this planned module, not an active implementation. Extend [D147-A](../../RUNTIME-ACCEPTANCE-147.md#d147-a) using isolated synthetic fixtures only.

Start two isolated process fixtures with different instance IDs and separated data paths while the first lacks required durability. Report first alive/not-ready and second ready if supported, without reusing first mount or merging readiness.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
