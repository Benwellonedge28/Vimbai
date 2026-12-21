<!-- Purchases candidate purchase contract; planned design only, no implementation claimed. -->

# Ownership

This file owns candidate purchase for purchases.

# Does not own

This file does not own supplier payment, Inventory mutation, statutory assessment or ledger posting; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Stage candidate and lineage only; cannot create payable, inventory or posting before appropriate owner

# Integration

~~~text
authorized receipt, invoice or purchase evidence
   ↓
Purchases candidate purchase contract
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

**Proposed; NotRun.** Rev176 named scenario (NotRun): PB85-08 (NotRun): OCR suggests USD 1,500 while verified visible total is USD 150 on original invoice. Expected: Keep extraction provisional; no native amount or payable admitted until verified. PB85-09 (NotRun): Two distinct supplier invoices have same date and amount, then one original ID is replayed. Expected: Keep separate scoped originals and one duplicate replay, with no second effect. Exercise the archived candidate purchase invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
