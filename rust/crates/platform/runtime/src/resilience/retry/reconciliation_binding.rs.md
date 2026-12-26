<!-- Runtime reconciliation binding contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the reconciliation binding contract for Runtime `resilience/retry`. Planned Rust target `src/resilience/retry/reconciliation_binding.rs`. See pinned design at source line 716. This contract does not claim the target is already implemented.

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only; no external dispatch, authorization, device or network action, or financial effect.

# Invariants

Resolve original owner outcome before dispatching any eligible retry. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

# Integration

~~~text
Scoped failed and unknown operations
   ↓
Runtime reconciliation binding contract
   ↓
Safe retry scheduling
~~~

# Scalability

No semantic limit is imposed on eligible resilience/retry work. Apply policy-controlled admission, resource tokens and explicit continuation/backpressure instead of hidden caps or lost work.

# Determinism

Pin configuration, scopes, owner versions and applicable source clocks. Order by qualified policy edition and durable original operation identity. Timing and retries cannot reinterpret an already recorded outcome.

# Resource safety

Use safe Rust. Release handles after cooperative drain, preserve uncertain work and apply approved reversible recovery only.

# Errors

Use typed CompatibilityBlocked / RestoreUnverified / CancellationPending / OutcomeUnknown outcomes. Do not turn denial, timeout, cancellation or uncertainty into success; preserve durable prior state.

# Serialization

Version the boundary fields `operation_id`, `attempt_id`, `policy`, `budget`, `outcome`. Use exact stable IDs, explicit clock/time units and typed scope. Store references and statuses, never serialized secrets.

# Testing

**Proposed; NotRun.** **Resilience, restart and upgrade (NotRun).** Enqueue a scoped operation, interrupt just before and just after owner persistence respectively. Use original intent to distinguish absent, committed and unknown; no duplicate owner effect or retry of altered intent. An approved upgrade that lacks compatible storage schema must block before activation. Queue loss causes explicit coverage failure. Verify the reconciliation binding result tracks its own scoped evidence; an unavailable owner result stays unresolved.
