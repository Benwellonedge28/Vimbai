<!-- Runtime controller contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the controller contract for Runtime `resilience/self_healing`. Planned Rust target `src/resilience/self_healing/controller.rs`. See pinned design at source line 702. This contract does not claim the target is already implemented.

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only; no external dispatch, authorization, device or network action, or financial effect.

# Invariants

Allow only approved scoped safe reversible recovery controls; no autonomous offensive workflows. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

# Integration

~~~text
Qualified faults and approved remediation
   ↓
Runtime controller contract
   ↓
Bounded owned recovery
~~~

# Scalability

No semantic limit is imposed on eligible resilience/self healing work. Apply policy-controlled admission, resource tokens and explicit continuation/backpressure instead of hidden caps or lost work.

# Determinism

Pin configuration, scopes, owner versions and applicable source clocks. Order by qualified policy edition and durable original operation identity. Timing and retries cannot reinterpret an already recorded outcome.

# Resource safety

Use safe Rust. Release handles after cooperative drain, preserve uncertain work and apply approved reversible recovery only.

# Errors

Use typed CompatibilityBlocked / RestoreUnverified / CancellationPending / OutcomeUnknown outcomes. Do not turn denial, timeout, cancellation or uncertainty into success; preserve durable prior state.

# Serialization

Version the boundary fields `scope`, `action_ref`, `fault_ref`, `policy_rev`. Use exact stable IDs, explicit clock/time units and typed scope. Store references and statuses, never serialized secrets.

# Testing

**Proposed; NotRun.** **Resilience, restart and upgrade (NotRun).** Enqueue a scoped operation, interrupt just before and just after owner persistence respectively. Use original intent to distinguish absent, committed and unknown; no duplicate owner effect or retry of altered intent. An approved upgrade that lacks compatible storage schema must block before activation. Queue loss causes explicit coverage failure. Verify the controller result tracks its own scoped evidence; an unavailable owner result stays unresolved.
