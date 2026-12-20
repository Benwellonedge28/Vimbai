<!-- Contracts integrity reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `evidence::integrity_reference` boundary at planned path `src/evidence/integrity_reference.rs`.

# Does not own

This file does not own database algorithms, identity, global Security policy, contract legal advice, payment transfer, Accounting recognition or Ledger posting; rely on competent source-owner interfaces; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Carry verification result from approved owner interface; integrity alone proves neither authority nor completeness. Verification of one object is not proof of completeness, rights or transition

# Integration

~~~text
competent authority and Documents evidence
   ↓
Contracts integrity reference contract
   ↓
Contracts qualification review
~~~

# Scalability

No semantic limit is imposed on eligible contract records. Bound work per attempted request and keep resumable state; backpressure never drops durable operations or changes authority

# Determinism

Pin authoritative scope, source cut, policy edition and ordering; use enforced committed revision followed by stable qualified ID as needed. Replays preserve intent and outcome rather than inferring from arrival order

# Resource safety

Use safe Rust. Release resource leases on cancellation and retain stable outcome lookup state. Materialize only approved fields and never hold a persistence transaction across external calls

# Errors

Expose typed EvidenceMissing / EvidenceMismatch dispositions. Definite no-write, unavailable and unknown-effect outcomes need separate handling; do not log private payloads

# Serialization

Use explicit versioned form with `source_owner, object_id, edition, verified_scope, decision`. Distinguish missing, withheld, invalid and numeric zero. Reject unknown state-changing semantics before mutation

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Approval is valid for A but document was updated to B. Verification and required policy do not carry forward. A Security decision that cannot be resolved leaves B blocked even when the document evidence remains routinely readable. Exercise the archived integrity reference invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
