<!-- Bonded Cargo Reference evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns bonded cargo reference for logistics. The pinned owner design declares `src/customs_coordination/bonded_cargo_reference.rs` at line 1787.

# Does not own

This file does not own stock posting, customs authority, external settlement or ledger posting.

# Invariants

Planned module, absent at the pin. LOGISTICS-DESIGN.md line 1787 specifies src/customs_coordination/bonded_cargo_reference.rs. Required behavior: Preserve restricted portion, facility and release requirement under exact scope.

# Integration

~~~text
authorized shipment, custodian or receiver evidence
   ↓
Bonded Cargo Reference evidence boundary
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

**Proposed; NotRun.** Receive conditional release for only seven of ten units. Expected: Keep three held and preserve applicable conditions; no blanket release. At the bonded cargo reference boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Required behavior: Preserve restricted portion, facility and release requirement under exact scope. Compare the independent source result, not an inferred write.
