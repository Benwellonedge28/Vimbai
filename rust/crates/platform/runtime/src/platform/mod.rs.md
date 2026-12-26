# Ownership

This file owns the platform module surface contract for Runtime `platform`. Planned Rust target `src/platform/mod.rs`. See pinned [design](../../RUNTIME-DESIGN.md) at source line 745. This contract does not claim the target is already implemented.

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only.

# Invariants

Compose these declared local contracts: `contract`, `filesystem`, `permissions`, `platform_capabilities`, `power_state`, `process`, `signals`. Module initialization must never be treated as authorization or successful domain execution. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

# Integration

```text
Operating-system adapters and host policy
   ↓
platform module surface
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

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/runtime/RUNTIME-DESIGN.md#L745) declares this planned module, not an active implementation. Extend [D147-A](../../RUNTIME-ACCEPTANCE-147.md#d147-a) using isolated synthetic fixtures only.

Select a registered platform adapter for an isolated runtime where optional probe is present but durable-store capability is absent. Report the available platform observation but do not enable a protected feature or switch adapters without explicit compatible registration.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
