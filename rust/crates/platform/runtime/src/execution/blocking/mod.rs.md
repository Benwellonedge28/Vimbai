# Ownership

This file owns the execution / blocking module surface contract for Runtime `execution/blocking`. Planned Rust target `src/execution/blocking/mod.rs`. See pinned [design](../../../RUNTIME-DESIGN.md) at source line 477. This contract does not claim the target is already implemented.

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only.

# Invariants

Isolate bounded blocking work from asynchronous lanes and classify still-running on cancellation honestly. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

# Integration

```text
Authorized blocking work and budget
   ↓
execution / blocking module surface
   ↓
Bounded blocking lane
```

Enter only through verified scopes. Persist durable intent and resolve approved owner outcomes by original identity; never infer success from message delivery.

# Scalability

No semantic limit is imposed on eligible execution/blocking work. Apply policy-controlled admission, resource tokens and explicit continuation/backpressure instead of hidden caps or lost work.

# Determinism

Pin configuration, scopes, owner versions and applicable source clocks. Order by approved queue and dependency order, then stable original operation ID. Timing and retries cannot reinterpret an already recorded outcome.

# Resource safety

Use safe Rust. Use safe Rust native structured concurrency, scoped bounded pools and explicit cancellation/join; no detached effect-bearing work.

# Errors

Use typed Overloaded / Cancelled / DependencyBlocked / OutcomeUnknown outcomes. Do not turn denial, timeout, cancellation or uncertainty into success; preserve durable prior state.

# Serialization

Version the boundary fields `operation_id`, `budget`, `cancellation`, `completion`. Use exact stable IDs, explicit clock/time units and typed scope. Store references and statuses, never serialized secrets.

# Testing

Apply [D147-C](../../../RUNTIME-ACCEPTANCE-147.md#d147-c) (NotRun). Race cancellation, admission exhaustion and resource release; exact owned quotas must reconcile. Exercise the stated invariant and assert exact original operation behavior.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/runtime/RUNTIME-DESIGN.md#L477) declares this planned module, not an active implementation. Extend [D147-C](../../../RUNTIME-ACCEPTANCE-147.md#d147-c) using isolated synthetic fixtures only.

Run a synthetic blocking job under one configured blocking slot and keep native nonblocking queue active independently. A second blocking job waits; cancellation retains explicit unfinished state until owned task joins and releases its slot once.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
