<!-- Purchases duplicate candidate contract; planned design only, no implementation claimed. -->

# Ownership

This file owns duplicate candidate for purchases.

# Does not own

This file does not own supplier payment, Inventory mutation, statutory assessment or ledger posting; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Identify probable duplicates without discarding distinct authoritative IDs

# Integration

~~~text
authorized receipt, invoice or purchase evidence
   ↓
Purchases duplicate candidate contract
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

**Proposed; NotRun.** Rev176 named scenario (NotRun): PB85-09 (NotRun): Two distinct supplier invoices have same date and amount, then one original ID is replayed. Expected: Keep separate scoped originals and one duplicate replay, with no second effect. Exercise the archived duplicate candidate invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
