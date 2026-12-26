# Ownership

This file owns the scheduling / admission module surface contract for Runtime `scheduling/admission`. Planned Rust target `src/scheduling/admission/mod.rs`. See pinned [design](../../../RUNTIME-DESIGN.md) at source line 548. This contract does not claim the target is already implemented.

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only.

# Invariants

Require current authorization and atomic budget grant before queue admission; backpressure never appears as claim accepted. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

# Integration

```text
Authorized submitted claims
   ↓
scheduling / admission module surface
   ↓
Scheduling admission gate
```

Enter only through verified scopes. Persist durable intent and resolve approved owner outcomes by original identity; never infer success from message delivery.

# Scalability

No semantic limit is imposed on eligible scheduling/admission work. Apply policy-controlled admission, resource tokens and explicit continuation/backpressure instead of hidden caps or lost work.

# Determinism

Pin configuration, scopes, owner versions and applicable source clocks. Order by approved queue and dependency order, then stable original operation ID. Timing and retries cannot reinterpret an already recorded outcome.

# Resource safety

Use safe Rust. Use safe Rust native structured concurrency, scoped bounded pools and explicit cancellation/join; no detached effect-bearing work.

# Errors

Use typed Overloaded / Cancelled / DependencyBlocked / OutcomeUnknown outcomes. Do not turn denial, timeout, cancellation or uncertainty into success; preserve durable prior state.

# Serialization

Version the boundary fields `operation_id`, `scope`, `budget`, `decision`. Use exact stable IDs, explicit clock/time units and typed scope. Store references and statuses, never serialized secrets.

# Testing

Apply [D147-C](../../../RUNTIME-ACCEPTANCE-147.md#d147-c) (NotRun). Race cancellation, admission exhaustion and resource release; exact owned quotas must reconcile. Exercise the stated invariant and assert exact original operation behavior.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/runtime/RUNTIME-DESIGN.md#L548) declares this planned path. Nothing here asserts implemented behavior. Extend [D147-C](../../../RUNTIME-ACCEPTANCE-147.md#d147-c) using only scoped synthetic fixtures:

With admission closed during shutdown, keep the pre-close job’s original receipt while refusing a later job before it takes queue capacity. Accepted earlier is not committed and refusal does not withdraw the earlier receipt.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
