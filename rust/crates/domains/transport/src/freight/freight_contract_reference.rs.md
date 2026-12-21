<!-- Freight Contract Reference; planned design only, no implementation claimed. -->

# Ownership

This file owns commercial terms and version. The pinned owner design declares `src/freight/freight_contract_reference.rs` at line 1265.

# Does not own

This file does not own independent inventory, custody, authorization or financial action outside the stated lane.

# Invariants

Revision 63 source observation at 2187ba166dcc (blob 2fa01aa130572c9f6ff259171e87680e29e74063): Planned module named on line 1265 of the pinned master; no implementation at this path. Proposed qualified behavior: Reference verified eligible terms and scope; quotes and currency mirrors do not authorize recognition without qualified input and source.

# Integration

~~~text
authorized shipment, custody or receipt evidence
   ↓
Freight Contract Reference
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

**Proposed; NotRun.** Given: Freight fee USD 40 with USD 30 verified eligible for cost allocation and USD 10 disputed. Expected: Keep disputed amount out of qualified landed costs; control amount, liability and payment separate. Apply the original fixture at this module boundary and retain explicit stage and source evidence.
