<!-- Rollback; planned design only, no implementation claimed. -->

# Ownership

This file owns the rollback contract for Runtime `bootstrap`. Planned Rust target `src/bootstrap/rollback.rs`. See pinned design at source line 356. This contract does not claim the target is already implemented. The pinned owner design declares `src/bootstrap/rollback.rs` at line 365.

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only.

# Invariants

Unwind allocated resources once in reverse dependency order; preserve uncertain outcomes. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

# Integration

~~~text
Approved configuration and dependencies
   ↓
Rollback
   ↓
Runtime startup gates
~~~

# Scalability

No semantic limit is imposed on eligible bootstrap work. Apply policy-controlled admission, resource tokens and explicit continuation/backpressure instead of hidden caps or lost work.

# Determinism

Pin configuration, scopes, owner versions and applicable source clocks. Order by dependency topology, config epoch and stable scoped instance identity. Timing and retries cannot reinterpret an already recorded outcome.

# Resource safety

Use safe Rust. Validate startup before allocating and unwind only actual owned resources in reverse dependency order.

# Errors

Use typed ConfigInvalid / CapabilityMissing / DependencyUnavailable / ScopedOperationDenied outcomes. Do not turn denial, timeout, cancellation or uncertainty into success; preserve durable prior state.

# Serialization

Version the boundary fields `instance_ref`, `config_rev`, `dependency_rev`, `state`. Use exact stable IDs, explicit clock/time units and typed scope. Store references and statuses, never serialized secrets.

# Testing

**Proposed; NotRun.** Fixture expected outcome: Prepare approved revision 7 requiring local durable storage. Store opens but cannot establish required durability, so report alive/not ready; do not pretend sequestered or fallback storage is approved. Withdraw the prior snapshot only after a complete authorized activation. Cancellation joins owned native children and releases their own quotas without changing unrelated scopes. Module assertion: Fail required storage qualification after two synthetic resources were opened. Release those resources in reverse order once and preserve unresolved owner outcomes.
