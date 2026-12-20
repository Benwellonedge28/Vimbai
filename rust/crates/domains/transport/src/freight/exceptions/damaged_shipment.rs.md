<!-- Damaged Shipment evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns physical damage exception typing. The pinned owner design declares `src/freight/exceptions/damaged_shipment.rs` at line 1288.

# Does not own

This file does not own independent inventory, custody, authorization or financial action outside the stated lane.

# Invariants

Revision 63 source observation at 2187ba166dcc (blob 2fa01aa130572c9f6ff259171e87680e29e74063): Planned module named on line 1288 of the pinned master; no implementation at this path. Proposed qualified behavior: Partition damaged supported units in custody and distinct held status; no authorization for payout or credit from report.

# Integration

~~~text
authorized shipment, custody or receipt evidence
   ↓
Damaged Shipment evidence boundary
   ↓
qualified transport, stock or commercial consumers
~~~

# Scalability

No semantic limit is imposed on eligible shipments, legs or records. Use explicit resource budgets and resumable continuations.

# Determinism

Pin stable identity, authority/version and actual temporal basis.

# Resource safety

Use Safe Rust, bounded buffers, checked units and cancellation.

# Errors

Distinguish refused, ambiguous, incomplete, stale and unknown outcomes.

# Serialization

Encode scoped consignment/leg, quantities, condition and cut, independent evidence kind, exact source version and owner receipt.

# Testing

**Proposed; NotRun.** Given: Seal found broken at a modal handover despite matching weights. Expected: Record discrepancy and hold affected unit, no automatic clean custody acceptance or release. At the damaged shipment boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Revision 63 source observation at 2187ba166dcc (blob 2fa01aa130572c9f6ff259171e87680e29e74063): Planned module named on line 1288 of the pinned master; no implementation at this path. Compare the independent source result, not an inferred write.
