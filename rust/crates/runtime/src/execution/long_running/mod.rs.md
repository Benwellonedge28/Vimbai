# Ownership

This file owns the execution / long running module surface contract for Runtime `execution/long_running`. Planned Rust target `src/execution/long_running/mod.rs`. See pinned [design](../../../RUNTIME-DESIGN.md) at source line 483. This contract does not claim the target is already implemented.

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only.

# Invariants

Use scoped durable checkpoints and independent owner reconciliation through resume; no autonomous external actions. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

# Integration

```text
Authorized cancellable work
   ↓
execution / long running module surface
   ↓
Durable progress and recovery
```

Enter only through verified scopes. Persist durable intent and resolve approved owner outcomes by original identity; never infer success from message delivery.

# Scalability

No semantic limit is imposed on eligible execution/long running work. Apply policy-controlled admission, resource tokens and explicit continuation/backpressure instead of hidden caps or lost work.

# Determinism

Pin configuration, scopes, owner versions and applicable source clocks. Order by approved queue and dependency order, then stable original operation ID. Timing and retries cannot reinterpret an already recorded outcome.

# Resource safety

Use safe Rust. Use safe Rust native structured concurrency, scoped bounded pools and explicit cancellation/join; no detached effect-bearing work.

# Errors

Use typed Overloaded / Cancelled / DependencyBlocked / OutcomeUnknown outcomes. Do not turn denial, timeout, cancellation or uncertainty into success; preserve durable prior state.

# Serialization

Version the boundary fields `operation_id`, `checkpoint`, `scope`, `outcome`. Use exact stable IDs, explicit clock/time units and typed scope. Store references and statuses, never serialized secrets.

# Testing

Apply [D147-C](../../../RUNTIME-ACCEPTANCE-147.md#d147-c) (NotRun). Race cancellation, admission exhaustion and resource release; exact owned quotas must reconcile. Exercise the stated invariant and assert exact original operation behavior.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/runtime/RUNTIME-DESIGN.md#L483) declares this planned module, not an active implementation. Extend [D147-C](../../../RUNTIME-ACCEPTANCE-147.md#d147-c) using isolated synthetic fixtures only.

Checkpoint a slow job before the drain deadline while its owner effect remains unresolved. Resume by the exact checkpoint and original ID; partial progress persists but does not report completed or invoke a new effect.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
