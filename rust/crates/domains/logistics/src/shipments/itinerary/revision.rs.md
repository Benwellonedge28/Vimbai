<!-- Revision evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns amend route without rewriting earlier legs. The pinned owner design declares `src/shipments/itinerary/revision.rs` at line 749.

# Does not own

This file does not own independent inventory, custody, authorization or financial action outside the stated lane.

# Invariants

Revision 63 source observation at 2187ba166dcc (blob 05a83b31aa9815e329dd4942e877dbdf2506b795): Planned module named on line 749 of the pinned master; no implementation at this path. Proposed qualified behavior: Record predecessor and effective date, keep historical custody intact, recheck roles before resumed operation.

# Integration

~~~text
authorized shipment, custody or receipt evidence
   ↓
Revision evidence boundary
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

**Proposed; NotRun.** Given: Expected delivery shifts past time-zone daylight-saving repeat. Expected: Store actual instants/offsets and local estimates separately without moving actual delivery history. At the revision boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Revision 63 source observation at 2187ba166dcc (blob 05a83b31aa9815e329dd4942e877dbdf2506b795): Planned module named on line 749 of the pinned master; no implementation at this path. Compare the independent source result, not an inferred write.
