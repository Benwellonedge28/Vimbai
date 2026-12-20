<!-- Location Freshness; planned design only, no implementation claimed. -->

# Ownership

This file owns current location qualification window. The pinned owner design declares `src/tracking/location_freshness.rs` at line 1783.

# Does not own

This file does not own independent inventory, custody, authorization or financial action outside the stated lane.

# Invariants

Revision 63 source observation at 2187ba166dcc (blob 2fa01aa130572c9f6ff259171e87680e29e74063): Planned module named on line 1783 of the pinned master; no implementation at this path. Proposed qualified behavior: Respect policy per source/cargo scope and authorized disclosure; do not display a stale last observation as live tracking.

# Integration

~~~text
authorized shipment, custody or receipt evidence
   ↓
Location Freshness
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

**Proposed; NotRun.** Given: A device captures proof offline with expired authorization or new route assignment. Expected: Preserve original private capture but no release until fresh permitted scope/expected revision; prevent stale cached read. Apply the original fixture at this module boundary and retain explicit stage and source evidence.
