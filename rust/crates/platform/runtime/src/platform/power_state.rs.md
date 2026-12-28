<!-- Power state; planned design only, no implementation claimed. -->

# Ownership

This file owns the power state contract for Runtime `platform`. Planned Rust target `src/platform/power_state.rs`. See pinned design at source line 649. This contract does not claim the target is already implemented. The planned target `src/platform/power_state.rs` is declared in its pinned owner design, line 751.

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only.

# Invariants

Observe low-power/suspend, never assume flush completed. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

# Integration

~~~text
Operating-system adapters and host policy
   ↓
Power state
   ↓
Runtime platform ports
~~~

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

**Proposed; NotRun.** Fixture expected outcome: Prepare approved revision 7 requiring local durable storage. Store opens but cannot establish required durability, so report alive/not ready; do not pretend sequestered or fallback storage is approved. Withdraw the prior snapshot only after a complete authorized activation. Cancellation joins owned native children and releases their own quotas without changing unrelated scopes. Module assertion: In the opened-but-unqualified store fixture a suspend acknowledgement is not flush evidence; report the last qualified local cut without asserting durable completion.
