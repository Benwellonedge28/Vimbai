<!-- Constrained; planned design only, no implementation claimed. -->

# Ownership

This file owns the constrained contract for Runtime `platform/providers`. Planned Rust target `src/platform/providers/constrained.rs`. See pinned design at source line 659. This contract does not claim the target is already implemented. The pinned owner design declares `src/platform/providers/constrained.rs` at line 761.

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only.

# Invariants

Prefer bounded local service enabled by policy, no silent data loss. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

# Integration

~~~text
Approved operating environment integrations
   ↓
Constrained
   ↓
Platform capabilities
~~~

# Scalability

No semantic limit is imposed on eligible platform/providers work. Apply policy-controlled admission, resource tokens and explicit continuation/backpressure instead of hidden caps or lost work.

# Determinism

Pin configuration, scopes, owner versions and applicable source clocks. Order by dependency topology, config epoch and stable scoped instance identity. Timing and retries cannot reinterpret an already recorded outcome.

# Resource safety

Use safe Rust. Validate startup before allocating and unwind only actual owned resources in reverse dependency order.

# Errors

Use typed ConfigInvalid / CapabilityMissing / DependencyUnavailable / ScopedOperationDenied outcomes. Do not turn denial, timeout, cancellation or uncertainty into success; preserve durable prior state.

# Serialization

Version the boundary fields `provider_ref`, `platform`, `feature_rev`, `qualification`. Use exact stable IDs, explicit clock/time units and typed scope. Store references and statuses, never serialized secrets.

# Testing

**Proposed; NotRun.** Fixture expected outcome: Prepare approved revision 7 requiring local durable storage. Store opens but cannot establish required durability, so report alive/not ready; do not pretend sequestered or fallback storage is approved. Withdraw the prior snapshot only after a complete authorized activation. Cancellation joins owned native children and releases their own quotas without changing unrelated scopes. Module assertion: At finite local resource budget, defer new work without dropping persisted items, and do not claim the missing required storage capability.
