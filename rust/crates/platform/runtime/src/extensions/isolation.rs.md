<!-- Isolation; planned design only, no implementation claimed. -->

# Ownership

This file owns the isolation contract for Runtime `extensions`. Planned Rust target `src/extensions/isolation.rs`. See pinned design at source line 1016. This contract does not claim the target is already implemented. The pinned owner design declares `src/extensions/isolation.rs` at line 1221.

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only.

# Invariants

Run within scoped capabilities and resource budget only. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

# Integration

~~~text
Approved restricted Runtime extensions
   ↓
Isolation
   ↓
Extension lifecycle
~~~

# Scalability

No semantic limit is imposed on eligible extensions work. Apply policy-controlled admission, resource tokens and explicit continuation/backpressure instead of hidden caps or lost work.

# Determinism

Pin configuration, scopes, owner versions and applicable source clocks. Order by approved queue and dependency order, then stable original operation ID. Timing and retries cannot reinterpret an already recorded outcome.

# Resource safety

Use safe Rust. Use safe Rust native structured concurrency, scoped bounded pools and explicit cancellation/join; no detached effect-bearing work.

# Errors

Use typed Overloaded / Cancelled / DependencyBlocked / OutcomeUnknown outcomes. Do not turn denial, timeout, cancellation or uncertainty into success; preserve durable prior state.

# Serialization

Version the boundary fields `extension_ref`, `scope`, `capability`, `edition`. Use exact stable IDs, explicit clock/time units and typed scope. Store references and statuses, never serialized secrets.

# Testing

**Proposed; NotRun.** Fixture expected outcome: Admit independent owned tasks under finite execution budget with competing same-scope claims. An overloaded queue defers rather than silently drops work. Stop admission, cooperatively cancel or join children at a bounded drain deadline; report unfinished or unknown separately. Accepted messages, partial local state and durable owner outcomes are never treated as one state. Module assertion: A delayed task in one extension's configured scope does not allocate another scope's reserved slots and retains its original status at drain.
