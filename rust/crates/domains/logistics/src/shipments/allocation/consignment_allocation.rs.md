<!-- Consignment Allocation; planned design only, no implementation claimed. -->

# Ownership

This file owns bounded assignment of child quantities. The pinned owner design declares `src/shipments/allocation/consignment_allocation.rs` at line 752.

# Does not own

This file does not own independent inventory, custody, authorization or financial action outside the stated lane.

# Invariants

Revision 63 source observation at 2187ba166dcc (blob 05a83b31aa9815e329dd4942e877dbdf2506b795): Planned module named on line 752 of the pinned master; no implementation at this path. Proposed qualified behavior: Use original consignment revision and durable scoped intent, preserve totals across split, no double assignment.

# Integration

~~~text
authorized shipment, custody or receipt evidence
   ↓
Consignment Allocation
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

**Proposed; NotRun.** Given: Split delivery has two legs sharing tracking number but different carrier namespaces. Expected: Preserve separate IDs/edges, qualify only verified identities and route generation, not aggregate amount alone. Apply the original fixture at this module boundary and retain explicit stage and source evidence.
