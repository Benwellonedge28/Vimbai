<!-- Dispatch Exception evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns bounded dispatch deviations. The pinned owner design declares `src/dispatch/dispatch_exception.rs` at line 1461.

# Does not own

This file does not own independent inventory, custody, authorization or financial action outside the stated lane.

# Invariants

Revision 63 source observation at 2187ba166dcc (blob 05a83b31aa9815e329dd4942e877dbdf2506b795): Planned module named on line 1461 of the pinned master; no implementation at this path. Proposed qualified behavior: Record authority and typed reasons, preserve original operation and forbid retry with substitute off-scope resource unless approved.

# Integration

~~~text
authorized shipment, custody or receipt evidence
   ↓
Dispatch Exception evidence boundary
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

**Proposed; NotRun.** Given: Two warehouse operators use same scarce cargo reservation during dispatch. Expected: One effect against eligible remaining quantity, conflicting release denied and no duplicate inventory movement. At the dispatch exception boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Revision 63 source observation at 2187ba166dcc (blob 05a83b31aa9815e329dd4942e877dbdf2506b795): Planned module named on line 1461 of the pinned master; no implementation at this path. Compare the independent source result, not an inferred write.
