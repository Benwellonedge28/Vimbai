<!-- Purchases contractual discount reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns contractual discount reference for purchases.

# Does not own

This file does not own supplier payment, Inventory mutation, statutory assessment or ledger posting; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Reference approved terms edition and scoped amount while preserving prior price evidence

# Integration

~~~text
authorized receipt, invoice or purchase evidence
   ↓
Purchases contractual discount reference contract
   ↓
authorized purchase, Payables or Accounting consumer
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

**Proposed; NotRun.** Rev176 named scenario (NotRun): PB85-07 (NotRun): Acknowledge order revision A but change supplier terms in revision B. Expected: Do not carry A's acknowledgement or qualified order state to B without new evidence. PB85-11 (NotRun): Record proposed rebate of USD 20 with incomplete verified achievement. Expected: Keep contingent only; no spend reduction, credit or settlement. Exercise the archived contractual discount reference invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
