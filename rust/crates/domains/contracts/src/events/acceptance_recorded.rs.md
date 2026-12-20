<!-- Contracts acceptance recorded contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `events::acceptance_recorded` boundary at planned path `src/events/acceptance_recorded.rs`.

# Does not own

This file does not own database algorithms, identity, global Security policy, contract legal advice, payment transfer, Accounting recognition or Ledger posting; rely on competent source-owner interfaces; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Emit approved acceptance revision with qualified quantity; do not imply whole contract fulfilled. Only a committed occurrence may be published, independently of broker acknowledgement

# Integration

~~~text
durably committed Contracts fact
   ↓
Contracts acceptance recorded contract
   ↓
Events delivery and idempotent listener
~~~

# Scalability

No semantic limit is imposed on eligible contract records. Bound work per attempted request and keep resumable state; backpressure never drops durable operations or changes authority

# Determinism

Pin authoritative scope, source cut, policy edition and ordering; use enforced committed revision followed by stable qualified ID as needed. Replays preserve intent and outcome rather than inferring from arrival order

# Resource safety

Use safe Rust. Release resource leases on cancellation and retain stable outcome lookup state. Materialize only approved fields and never hold a persistence transaction across external calls

# Errors

Expose typed FactUncommitted / OutcomeUnknown dispositions. Definite no-write, unavailable and unknown-effect outcomes need separate handling; do not log private payloads

# Serialization

Use explicit versioned form with `occurrence_id, fact_version, operation_id, source_revision`. Distinguish missing, withheld, invalid and numeric zero. Reject unknown state-changing semantics before mutation

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Worker publishes then loses its delivery checkpoint and retries. Two attempts share one occurrence ID and produce one logical consumer effect. Rollback emits none. Exercise the archived acceptance recorded invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
