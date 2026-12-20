<!-- Duty Reference evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns duty reference for logistics. The pinned owner design declares `src/customs_coordination/duty_reference.rs` at line 1789.

# Does not own

This file does not own stock posting, customs authority, external settlement or ledger posting.

# Invariants

Planned module, absent at the pin. LOGISTICS-DESIGN.md line 1789 specifies src/customs_coordination/duty_reference.rs. Required behavior: Keep estimated, assessed and separately observed duty settlement as independent evidence states.

# Integration

~~~text
authorized shipment, custodian or receiver evidence
   ↓
Duty Reference evidence boundary
   ↓
authorized logistics, Inventory or Costing consumer
~~~

# Scalability

No semantic limit is imposed on qualified records, native amounts or revisions. Use configurable budgets and stable cursors.

# Determinism

Freeze exact party, scope, source cut, currency and revisions. Equivalent replay cannot change monetary allocation.

# Resource safety

Use Safe Rust. Bound resource use, resume verified checkpoints and release transient state on cancellation.

# Errors

Distinguish invalid, unauthorized, partial, incomplete, conflicting and unknown outcomes. Never report unverified effects.

# Serialization

Use versioned exact native values and canonical scope, evidence and revision links. Minimize disclosed information.

# Testing

**Proposed; NotRun.** Receive three accepted line costs USD 70 goods, USD 10 freight and USD 5 verified handling, with duty unknown. Expected: Show known subtotal USD 85 and incomplete duty; no final landed cost. At the duty reference boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Required behavior: Keep estimated, assessed and separately observed duty settlement as independent evidence states. Compare the independent source result, not an inferred write.
