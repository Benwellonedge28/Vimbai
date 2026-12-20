<!-- Contracts reconciliation result contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `reconciliation::reconciliation_result` boundary at planned path `src/reconciliation/reconciliation_result.rs`.

# Does not own

This file does not own database algorithms, identity, global Security policy, contract legal advice, payment transfer, Accounting recognition or Ledger posting; rely on competent source-owner interfaces; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Return matched, mismatched, incomparable or unknown with evidence and coverage. Matching amount or transport status without owner and identity is insufficient

# Integration

~~~text
independently verified source records
   ↓
Contracts reconciliation result contract
   ↓
Contracts comparison and owner remediation
~~~

# Scalability

No semantic limit is imposed on eligible contract records. Bound work per attempted request and keep resumable state; backpressure never drops durable operations or changes authority

# Determinism

Pin authoritative scope, source cut, policy edition and ordering; use enforced committed revision followed by stable qualified ID as needed. Replays preserve intent and outcome rather than inferring from arrival order

# Resource safety

Use safe Rust. Release resource leases on cancellation and retain stable outcome lookup state. Materialize only approved fields and never hold a persistence transaction across external calls

# Errors

Expose typed ReferenceMismatch / UnverifiedOutcome dispositions. Definite no-write, unavailable and unknown-effect outcomes need separate handling; do not log private payloads

# Serialization

Use explicit versioned form with `scope, left_cut, right_cut, discrepancy_ref`. Distinguish missing, withheld, invalid and numeric zero. Reject unknown state-changing semantics before mutation

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): A USD30 payment reference matches an invoice amount but belongs to another Book and original request. Fail reconciliation. Correct authorized source may verify settlement, while posting remains a separate owner result. Exercise the archived reconciliation result invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
