<!-- Runtime discontinuity contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the discontinuity contract for Runtime `foundation/time`. Planned Rust target `src/foundation/time/discontinuity.rs`. See pinned design at source line 332. This contract does not claim the target is already implemented.

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only; no external dispatch, authorization, device or network action, or financial effect.

# Invariants

Detect observed wall-clock jump and separate logical ordering. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

# Integration

~~~text
Approved monotonic and wall clocks
   ↓
Runtime discontinuity contract
   ↓
Runtime deadlines and observations
~~~

# Scalability

No semantic limit is imposed on eligible foundation/time work. Apply policy-controlled admission, resource tokens and explicit continuation/backpressure instead of hidden caps or lost work.

# Determinism

Pin configuration, scopes, owner versions and applicable source clocks. Order by dependency topology, config epoch and stable scoped instance identity. Timing and retries cannot reinterpret an already recorded outcome.

# Resource safety

Use safe Rust. Validate startup before allocating and unwind only actual owned resources in reverse dependency order.

# Errors

Use typed ConfigInvalid / CapabilityMissing / DependencyUnavailable / ScopedOperationDenied outcomes. Do not turn denial, timeout, cancellation or uncertainty into success; preserve durable prior state.

# Serialization

Version the boundary fields `clock_ref`, `instant`, `deadline`, `uncertainty`. Use exact stable IDs, explicit clock/time units and typed scope. Store references and statuses, never serialized secrets.

# Testing

**Proposed; NotRun.** **Startup, compatibility and resource ownership (NotRun).** Prepare approved revision 7 requiring local durable storage. Store opens but cannot establish required durability, so report alive/not ready; do not pretend sequestered or fallback storage is approved. Withdraw the prior snapshot only after a complete authorized activation. Cancellation joins owned native children and releases their own quotas without changing unrelated scopes. Verify the discontinuity result tracks its own scoped evidence; an unavailable owner result stays unresolved.
