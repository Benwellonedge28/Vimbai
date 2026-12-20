<!-- Procurement currency comparison contract; planned design only, no implementation claimed. -->

# Ownership

This file owns currency comparison for procurement.

# Does not own

This file does not own external communication, budget issuance, receipt mutation or ledger posting; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Require explicit authorized FX cut and retained native values; missing inputs make offers incomparable

# Integration

~~~text
authorized supplier, requirement or offer evidence
   ↓
Procurement currency comparison contract
   ↓
authorized procurement, Budgeting or purchase-order consumer
~~~

# Scalability

No semantic limit is imposed on qualified records, native amounts or revisions. Use configurable budgets and stable cursors

# Determinism

Freeze exact party, scope, source cut, currency and revisions. Equivalent replay cannot change monetary allocation

# Resource safety

Use Safe Rust. Bound resource use, resume verified checkpoints and release transient state on cancellation

# Errors

Distinguish invalid, unauthorized, partial, incomplete, conflicting and unknown outcomes. Never report unverified effects

# Serialization

Use versioned exact native values and canonical scope, evidence and revision links. Minimize disclosed information

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): PB85-03 (NotRun): Two evaluators return equal score under same verified inputs. Expected: Use documented tie rule or manual adjudication; do not silently select first arrival. PB85-07 (NotRun): Acknowledge order revision A but change supplier terms in revision B. Expected: Do not carry A's acknowledgement or qualified order state to B without new evidence. Exercise the archived currency comparison invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
