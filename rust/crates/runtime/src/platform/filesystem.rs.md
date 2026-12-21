<!-- Filesystem; planned design only, no implementation claimed. -->

# Ownership

This file owns the filesystem contract for Runtime `platform`. Planned Rust target `src/platform/filesystem.rs`. See pinned [design](../../RUNTIME-DESIGN.md) at source line 645. This contract does not claim the target is already implemented. The pinned owner design declares `src/platform/filesystem.rs` at line 747.

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only.

# Invariants

Platform local file observations cannot assert supported provider durability or startup readiness. Use safe authorized scoped filesystem handles, bounded I/O and no validation by path label alone. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

# Integration

~~~text
Operating-system adapters and host policy
   ↓
Filesystem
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

**Proposed; NotRun.** Archived integration scenario: Startup, compatibility and resource ownership (NotRun). Prepare approved revision 7 requiring local durable storage. Store opens but cannot establish required durability, so report alive/not ready; do not pretend sequestered or fallback storage is approved. Withdraw the prior snapshot only after a complete authorized activation. Cancellation joins owned native children and releases their own quotas without changing unrelated scopes. Isolated module check: A toy filesystem path is reachable but its provider lacks required durability observation. Healthy path and unqualified store stay distinct.
