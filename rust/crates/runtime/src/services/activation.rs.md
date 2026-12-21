<!-- Activation; planned design only, no implementation claimed. -->

# Ownership

This file owns the activation contract for Runtime `services`. Planned Rust target `src/services/activation.rs`. See pinned design at source line 371. This contract does not claim the target is already implemented. The pinned owner design declares `src/services/activation.rs` at line 399.

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only.

# Invariants

Start dependency-eligible services only; readiness is independently proven. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

# Integration

~~~text
Registered and authorized service descriptors
   ↓
Activation
   ↓
Service activation/handles
~~~

# Scalability

No semantic limit is imposed on eligible services work. Apply policy-controlled admission, resource tokens and explicit continuation/backpressure instead of hidden caps or lost work.

# Determinism

Pin configuration, scopes, owner versions and applicable source clocks. Order by approved queue and dependency order, then stable original operation ID. Timing and retries cannot reinterpret an already recorded outcome.

# Resource safety

Use safe Rust. Use safe Rust native structured concurrency, scoped bounded pools and explicit cancellation/join; no detached effect-bearing work.

# Errors

Use typed Overloaded / Cancelled / DependencyBlocked / OutcomeUnknown outcomes. Do not turn denial, timeout, cancellation or uncertainty into success; preserve durable prior state.

# Serialization

Version the boundary fields `service_ref`, `scope`, `version`, `state`. Use exact stable IDs, explicit clock/time units and typed scope. Store references and statuses, never serialized secrets.

# Testing

**Proposed; NotRun.** Fixture expected outcome: Admit independent owned tasks under finite execution budget with competing same-scope claims. An overloaded queue defers rather than silently drops work. Stop admission, cooperatively cancel or join children at a bounded drain deadline; report unfinished or unknown separately. Accepted messages, partial local state and durable owner outcomes are never treated as one state. Module assertion: A runnable dependency graph is not sufficient to activate a service declaring current owner durability. Expose alive independently from ready during qualification refusal.
