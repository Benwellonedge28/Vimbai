<!-- Consumer lifecycle; planned design only, no implementation claimed. -->

# Ownership

This file owns the consumer lifecycle contract for Runtime `events`. Planned Rust target `src/events/consumer_lifecycle.rs`. See pinned design at source line 990. This contract does not claim the target is already implemented. The pinned owner design declares `src/events/consumer_lifecycle.rs` at line 1188.

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only.

# Invariants

Bind supervised start, pause and drain to consumer scope; delivered remains distinct from applied. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

# Integration

~~~text
Platform Events and qualified worker outcomes
   ↓
Consumer lifecycle
   ↓
Runtime event orchestration
~~~

# Scalability

No semantic limit is imposed on eligible events work. Apply policy-controlled admission, resource tokens and explicit continuation/backpressure instead of hidden caps or lost work.

# Determinism

Pin configuration, scopes, owner versions and applicable source clocks. Order by approved queue and dependency order, then stable original operation ID. Timing and retries cannot reinterpret an already recorded outcome.

# Resource safety

Use safe Rust. Use safe Rust native structured concurrency, scoped bounded pools and explicit cancellation/join; no detached effect-bearing work.

# Errors

Use typed Overloaded / Cancelled / DependencyBlocked / OutcomeUnknown outcomes. Do not turn denial, timeout, cancellation or uncertainty into success; preserve durable prior state.

# Serialization

Version the boundary fields `event_ref`, `owner_ref`, `operation_id`, `pressure`. Use exact stable IDs, explicit clock/time units and typed scope. Store references and statuses, never serialized secrets.

# Testing

**Proposed; NotRun.** Fixture expected outcome: Admit independent owned tasks under finite execution budget with competing same-scope claims. An overloaded queue defers rather than silently drops work. Stop admission, cooperatively cancel or join children at a bounded drain deadline; report unfinished or unknown separately. Accepted messages, partial local state and durable owner outcomes are never treated as one state. Module assertion: Stop admission before draining the consumer queue. Acknowledged pending tasks should retain observable unapplied status rather than becoming complete by shutdown.
