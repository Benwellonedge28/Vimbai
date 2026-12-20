<!-- Procurement consumption reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns consumption reference for procurement.

# Does not own

This file does not own external communication, budget issuance, receipt mutation or ledger posting; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Separate approved reservation, qualified receipt and applied cost; same economic obligation cannot consume twice

# Integration

~~~text
authorized supplier, requirement or offer evidence
   ↓
Procurement consumption reference contract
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

**Proposed; NotRun.** Rev176 named scenario (NotRun): PB85-05 (NotRun): Create two USD 60 commitments against USD 100 verified capacity concurrently. Expected: Admit at most one, with USD 40 remaining; approval alone is not reservation. PB85-10 (NotRun): Qualify seven units of USD 2 but supplier invoice covers ten. Expected: Verify USD 14 only and USD 6 discrepancy; no inferred authorization of balance. Exercise the archived consumption reference invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
