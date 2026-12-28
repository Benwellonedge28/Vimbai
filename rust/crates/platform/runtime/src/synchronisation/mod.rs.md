# Ownership

This file owns the synchronisation module surface contract for Runtime `synchronisation`. Planned Rust target `src/synchronisation/mod.rs`. See pinned [design](../../RUNTIME-DESIGN.md) at source line 1112. This contract does not claim the target is already implemented.

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only.

# Invariants

Compose these declared local contracts: `activation`, `backpressure`, `progress`, `recovery`, `scheduling`, `service_binding`. Module initialization must never be treated as authorization or successful domain execution. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

# Integration

```text
Offline Sync owner streams
   ↓
synchronisation module surface
   ↓
Runtime synchronisation orchestration
```

Enter only through verified scopes. Persist durable intent and resolve approved owner outcomes by original identity; never infer success from message delivery.

# Scalability

No semantic limit is imposed on eligible synchronisation work. Apply policy-controlled admission, resource tokens and explicit continuation/backpressure instead of hidden caps or lost work.

# Determinism

Pin configuration, scopes, owner versions and applicable source clocks. Order by durable checkpoint, scoped operation ID and owner commit sequence. Timing and retries cannot reinterpret an already recorded outcome.

# Resource safety

Use safe Rust. Pin safe fallback depth, retain immutable checkpoint and release local guards before owner lookup.

# Errors

Use typed DurabilityUnproven / RestoreBlocked / StaleAuthority / OutcomeUnknown outcomes. Do not turn denial, timeout, cancellation or uncertainty into success; preserve durable prior state.

# Serialization

Version the boundary fields `scope`, `operation_id`, `checkpoint`, `owner_revision`. Use exact stable IDs, explicit clock/time units and typed scope. Store references and statuses, never serialized secrets.

# Testing

Apply [D147-D](../../RUNTIME-ACCEPTANCE-147.md#d147-d) (NotRun). Reconcile uncertain commit by original ID, and require independently verified restore before readiness. Exercise the stated invariant and assert exact original operation behavior.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/runtime/RUNTIME-DESIGN.md#L1112) declares this planned module, not an active implementation. Extend [D147-D](../../RUNTIME-ACCEPTANCE-147.md#d147-d) using isolated synthetic fixtures only.

Transport acknowledges a local batch whose owner state is still unavailable. Keep transport and source application checkpoints separate; retry by original identity after reconnect without duplicate application or premature checkpoint advancement.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
