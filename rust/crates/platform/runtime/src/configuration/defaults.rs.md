<!-- Defaults; planned design only, no implementation claimed. -->

# Ownership

This file owns the defaults contract for Runtime `configuration`. Planned Rust target `src/configuration/defaults.rs`. See pinned design at source line 340. This contract does not claim the target is already implemented. The pinned owner design declares `src/configuration/defaults.rs` at line 349.

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only.

# Invariants

Declare safe defaults; never default missing required credentials, authority or durability. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

# Integration

~~~text
Authorized versioned configuration sources
   ↓
Defaults
   ↓
Runtime snapshot admission
~~~

# Scalability

No semantic limit is imposed on eligible configuration work. Apply policy-controlled admission, resource tokens and explicit continuation/backpressure instead of hidden caps or lost work.

# Determinism

Pin configuration, scopes, owner versions and applicable source clocks. Order by dependency topology, config epoch and stable scoped instance identity. Timing and retries cannot reinterpret an already recorded outcome.

# Resource safety

Use safe Rust. Validate startup before allocating and unwind only actual owned resources in reverse dependency order.

# Errors

Use typed ConfigInvalid / CapabilityMissing / DependencyUnavailable / ScopedOperationDenied outcomes. Do not turn denial, timeout, cancellation or uncertainty into success; preserve durable prior state.

# Serialization

Version the boundary fields `config_rev`, `source_ref`, `precedence`, `qualification`. Use exact stable IDs, explicit clock/time units and typed scope. Store references and statuses, never serialized secrets.

# Testing

**Proposed; NotRun.** Fixture expected outcome: Prepare approved revision 7 requiring local durable storage. Store opens but cannot establish required durability, so report alive/not ready; do not pretend sequestered or fallback storage is approved. Withdraw the prior snapshot only after a complete authorized activation. Cancellation joins owned native children and releases their own quotas without changing unrelated scopes. Module assertion: Open a configured provider that cannot prove revision 7 durability. Defaults must not replace the explicit requirement; leave readiness false and retain the nominated profile.
