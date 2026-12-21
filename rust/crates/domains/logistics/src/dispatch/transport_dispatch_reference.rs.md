<!-- Transport Dispatch Reference; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped operational dispatch proof. The pinned owner design declares `src/dispatch/transport_dispatch_reference.rs` at line 1459.

# Does not own

This file does not own independent inventory, custody, authorization or financial action outside the stated lane.

# Invariants

Revision 63 source observation at 2187ba166dcc (blob 05a83b31aa9815e329dd4942e877dbdf2506b795): Planned module named on line 1459 of the pinned master; no implementation at this path. Proposed qualified behavior: Read authoritative Transport operation, vehicle and version. Correlated shipment IDs alone do not imply handover.

# Integration

~~~text
authorized shipment, custody or receipt evidence
   ↓
Transport Dispatch Reference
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
