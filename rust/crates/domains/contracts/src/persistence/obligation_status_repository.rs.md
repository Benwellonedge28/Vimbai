<!-- Contracts obligation status repository contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `persistence::obligation_status_repository` boundary at planned path `src/persistence/obligation_status_repository.rs`.

# Does not own

This file does not own database algorithms, identity, global Security policy, contract legal advice, payment transfer, Accounting recognition or Ledger posting; rely on competent source-owner interfaces; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Retain each qualified quantity/state fact and linked surviving obligation. Compare, record effect/outcome and append outbox durably as one unit

# Integration

~~~text
qualified owner mutation
   ↓
Contracts obligation status repository contract
   ↓
Contracts storage provider
~~~

# Scalability

No semantic limit is imposed on eligible contract records. Bound work per attempted request and keep resumable state; backpressure never drops durable operations or changes authority

# Determinism

Pin authoritative scope, source cut, policy edition and ordering; use enforced committed revision followed by stable qualified ID as needed. Replays preserve intent and outcome rather than inferring from arrival order

# Resource safety

Use safe Rust. Release resource leases on cancellation and retain stable outcome lookup state. Materialize only approved fields and never hold a persistence transaction across external calls

# Errors

Expose typed RevisionConflict / UnsupportedAtomicity dispositions. Definite no-write, unavailable and unknown-effect outcomes need separate handling; do not log private payloads

# Serialization

Use explicit versioned form with `aggregate_id, expected_revision, original_operation, outbox_ref`. Distinguish missing, withheld, invalid and numeric zero. Reject unknown state-changing semantics before mutation

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Two different execution requests race one aggregate revision. Exactly one eligible revision, original outcome and outbox occurrence commit. Same key and changed input returns conflict, while genuine retry returns original outcome. Exercise the archived obligation status repository invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
