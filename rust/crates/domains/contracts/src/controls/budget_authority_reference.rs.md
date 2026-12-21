<!-- Contracts budget authority reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `controls::budget_authority_reference` boundary at planned path `src/controls/budget_authority_reference.rs`.

# Does not own

This file does not own database algorithms, identity, global Security policy, contract legal advice, payment transfer, Accounting recognition or Ledger posting; rely on competent source-owner interfaces; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Record qualified owner decision for exact currency and amount; no local approval substitute. Disallow protected effects without required governing evidence

# Integration

~~~text
scoped action and authoritative controls
   ↓
Contracts budget authority reference contract
   ↓
Contracts eligibility decision
~~~

# Scalability

No semantic limit is imposed on eligible contract records. Bound work per attempted request and keep resumable state; backpressure never drops durable operations or changes authority

# Determinism

Pin authoritative scope, source cut, policy edition and ordering; use enforced committed revision followed by stable qualified ID as needed. Replays preserve intent and outcome rather than inferring from arrival order

# Resource safety

Use safe Rust. Release resource leases on cancellation and retain stable outcome lookup state. Materialize only approved fields and never hold a persistence transaction across external calls

# Errors

Expose typed ControlUnresolved / DecisionUnavailable dispositions. Definite no-write, unavailable and unknown-effect outcomes need separate handling; do not log private payloads

# Serialization

Use explicit versioned form with `action, decision_ref, reviewed_revision, effect_scope`. Distinguish missing, withheld, invalid and numeric zero. Reject unknown state-changing semantics before mutation

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Approval is valid for A but document was updated to B. Verification and required policy do not carry forward. A Security decision that cannot be resolved leaves B blocked even when the document evidence remains routinely readable. Exercise the archived budget authority reference invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
