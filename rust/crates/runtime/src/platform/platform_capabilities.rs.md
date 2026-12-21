<!-- Platform capabilities; planned design only, no implementation claimed. -->

# Ownership

This file owns the platform capabilities contract for Runtime `platform`. Planned Rust target `src/platform/platform_capabilities.rs`. See pinned design at source line 650. This contract does not claim the target is already implemented. The pinned owner design declares `src/platform/platform_capabilities.rs` at line 752.

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only.

# Invariants

Advertise proven capabilities separately from desired configuration. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

# Integration

~~~text
Operating-system adapters and host policy
   ↓
Platform capabilities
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

**Proposed; NotRun.** Fixture expected outcome: Prepare approved revision 7 requiring local durable storage. Store opens but cannot establish required durability, so report alive/not ready; do not pretend sequestered or fallback storage is approved. Withdraw the prior snapshot only after a complete authorized activation. Cancellation joins owned native children and releases their own quotas without changing unrelated scopes. Module assertion: Report observed read capability and configured durability as different fields; readiness must consult proven support rather than desired configuration.
