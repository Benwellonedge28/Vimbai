<!-- Procurement opening decision contract; planned design only, no implementation claimed. -->

# Ownership

This file owns opening decision for procurement.

# Does not own

This file does not own external communication, budget issuance, receipt mutation or ledger posting; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Record authorized admission with exact witnesses, never inferred from scheduled timer alone

# Integration

~~~text
authorized supplier, requirement or offer evidence
   ↓
Procurement opening decision contract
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

**Proposed; NotRun.** Rev176 named scenario (NotRun): PB85-01 (NotRun): Submit a sealed bid under a configured closing time, then attempt opening before authorization. Expected: Keep offered receipt visible without exposing bid contents; no opening effect. PB85-03 (NotRun): Two evaluators return equal score under same verified inputs. Expected: Use documented tie rule or manual adjudication; do not silently select first arrival. Exercise the archived opening decision invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
