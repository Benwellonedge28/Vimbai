<!-- Contracts interrupted termination contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `resilience::interrupted_termination` boundary at planned path `src/resilience/interrupted_termination.rs`.

# Does not own

This file does not own database algorithms, identity, global Security policy, contract legal advice, payment transfer, Accounting recognition or Ledger posting; rely on competent source-owner interfaces; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Reconcile effective transition and survive-scope links before taking follow-up action. Distinguish known no-effect from unknown; never send a fresh operation to resolve ambiguity

# Integration

~~~text
observed interruption or unavailable dependency
   ↓
Contracts interrupted termination contract
   ↓
Contracts retry and owner lookup coordinator
~~~

# Scalability

No semantic limit is imposed on eligible contract records. Bound work per attempted request and keep resumable state; backpressure never drops durable operations or changes authority

# Determinism

Pin authoritative scope, source cut, policy edition and ordering; use enforced committed revision followed by stable qualified ID as needed. Replays preserve intent and outcome rather than inferring from arrival order

# Resource safety

Use safe Rust. Release resource leases on cancellation and retain stable outcome lookup state. Materialize only approved fields and never hold a persistence transaction across external calls

# Errors

Expose typed DependencyUnavailable / OutcomeUnknown dispositions. Definite no-write, unavailable and unknown-effect outcomes need separate handling; do not log private payloads

# Serialization

Use explicit versioned form with `original_operation, last_verified_stage, owner_ref`. Distinguish missing, withheld, invalid and numeric zero. Reject unknown state-changing semantics before mutation

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Terminate worker after authoritative execution commits but before response. Recovery by original identity returns that durable result with no second execution. An unverified rebuilt operative pointer prevents reopening writes. Exercise the archived interrupted termination invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
