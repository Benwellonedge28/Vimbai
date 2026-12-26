<!-- Src Bootstrap interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `builder.rs`, `dependency_graph.rs`, `initialisation.rs`, `preflight.rs`, `readiness.rs`, `rollback.rs`. The pinned owner design declares `src/bootstrap/mod.rs` at line 359.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared local contracts: `builder`, `dependency_graph`, `initialisation`, `preflight`, `readiness`, `rollback`. Module initialization must never be treated as authorization or successful domain execution. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect. Verify the declared composition of these previously qualified child contracts: `builder.rs`, `dependency_graph.rs`, `initialisation.rs`, `preflight.rs`, `readiness.rs`, `rollback.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Approved configuration and dependencies
   ↓
Src Bootstrap interface composition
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

**Proposed; NotRun.** Startup, compatibility and resource ownership (NotRun). Prepare approved revision 7 requiring local durable storage. Store opens but cannot establish required durability, so report alive/not ready; do not pretend sequestered or fallback storage is approved. Withdraw the prior snapshot only after a complete authorized activation. Cancellation joins owned native children and releases their own quotas without changing unrelated scopes. For this module, compare closure over `builder.rs`, `dependency_graph.rs`, `initialisation.rs`, `preflight.rs`, `readiness.rs`, `rollback.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
