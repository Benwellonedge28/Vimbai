# Ownership

This file owns the resilience / overload module surface contract for Runtime `resilience/overload`. Planned Rust target `src/resilience/overload/mod.rs`. See pinned [design](../../../RUNTIME-DESIGN.md) at source line 848. This contract does not claim the target is already implemented.

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only.

# Invariants

Compose these declared local contracts: `admission_binding`, `congestion_binding`, `load_shedding`, `recovery`, `runaway_tasks`. Module initialization must never be treated as authorization or successful domain execution. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

# Integration

```text
Qualified workload and queue measurements
   ↓
resilience / overload module surface
   ↓
Bounded overload handling
```

Enter only through verified scopes. Persist durable intent and resolve approved owner outcomes by original identity; never infer success from message delivery.

# Scalability

No semantic limit is imposed on eligible resilience/overload work. Apply policy-controlled admission, resource tokens and explicit continuation/backpressure instead of hidden caps or lost work.

# Determinism

Pin configuration, scopes, owner versions and applicable source clocks. Order by qualified policy edition and durable original operation identity. Timing and retries cannot reinterpret an already recorded outcome.

# Resource safety

Use safe Rust. Release handles after cooperative drain, preserve uncertain work and apply approved reversible recovery only.

# Errors

Use typed CompatibilityBlocked / RestoreUnverified / CancellationPending / OutcomeUnknown outcomes. Do not turn denial, timeout, cancellation or uncertainty into success; preserve durable prior state.

# Serialization

Version the boundary fields `scope`, `capacity`, `pressure`, `admission`. Use exact stable IDs, explicit clock/time units and typed scope. Store references and statuses, never serialized secrets.

# Testing

Apply [D147-G](../../../RUNTIME-ACCEPTANCE-147.md#d147-g) (NotRun). Inject failure across local commit and verify independent owner resolution without duplicate state or approval bypass. Exercise the stated invariant and assert exact original operation behavior.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/runtime/RUNTIME-DESIGN.md#L848) declares this planned path. Nothing here asserts implemented behavior. Extend [D147-G](../../../RUNTIME-ACCEPTANCE-147.md#d147-g) using only scoped synthetic fixtures:

Drive an isolated queue over its bounded admitted work and leave one in-flight outcome unresolved. Reject/defer new excess work with explicit status and retain the existing operation identity; overload response is not completion and retry cannot duplicate it.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
