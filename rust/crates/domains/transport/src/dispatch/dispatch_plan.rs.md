<!-- Dispatch Plan evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns resource and trip structure. The pinned owner design declares `src/dispatch/dispatch_plan.rs` at line 987.

# Does not own

This file does not own independent inventory, custody, authorization or financial action outside the stated lane.

# Invariants

Revision 63 source observation at 2187ba166dcc (blob 2fa01aa130572c9f6ff259171e87680e29e74063): Planned module named on line 987 of the pinned master; no implementation at this path. Proposed qualified behavior: Hold proposed allocations separately from approved schedule and actual operational dispatch; preserve valid time zones and generation.

# Integration

~~~text
authorized shipment, custody or receipt evidence
   ↓
Dispatch Plan evidence boundary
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

**Proposed; NotRun.** Given: Two warehouse operators use same scarce cargo reservation during dispatch. Expected: One effect against eligible remaining quantity, conflicting release denied and no duplicate inventory movement. At the dispatch plan boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Revision 63 source observation at 2187ba166dcc (blob 2fa01aa130572c9f6ff259171e87680e29e74063): Planned module named on line 987 of the pinned master; no implementation at this path. Compare the independent source result, not an inferred write.
