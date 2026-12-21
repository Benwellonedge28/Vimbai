<!-- Contracts cached authority reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `offline::cached_authority_reference` boundary at planned path `src/offline/cached_authority_reference.rs`.

# Does not own

This file does not own database algorithms, identity, global Security policy, contract legal advice, payment transfer, Accounting recognition or Ledger posting; rely on competent source-owner interfaces; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Cache scoped evidence and freshness with no restoration of revoked authority. Local durability is not competent approval, effect or restoration of access

# Integration

~~~text
authorized local draft and capture clients
   ↓
Contracts cached authority reference contract
   ↓
Contracts reconnect queue
~~~

# Scalability

No semantic limit is imposed on eligible contract records. Bound work per attempted request and keep resumable state; backpressure never drops durable operations or changes authority

# Determinism

Pin authoritative scope, source cut, policy edition and ordering; use enforced committed revision followed by stable qualified ID as needed. Replays preserve intent and outcome rather than inferring from arrival order

# Resource safety

Use safe Rust. Release resource leases on cancellation and retain stable outcome lookup state. Materialize only approved fields and never hold a persistence transaction across external calls

# Errors

Expose typed FreshnessUnknown / Deferred dispositions. Definite no-write, unavailable and unknown-effect outcomes need separate handling; do not log private payloads

# Serialization

Use explicit versioned form with `local_operation, cached_edition, captured_at, scope`. Distinguish missing, withheld, invalid and numeric zero. Reject unknown state-changing semantics before mutation

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): An offline draft receives a sync acknowledgement, then the user’s grant is revoked before application. Preserve authorized recovery options; no protected Contracts effect, accepted edition or restored grant follows. Exercise the archived cached authority reference invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
