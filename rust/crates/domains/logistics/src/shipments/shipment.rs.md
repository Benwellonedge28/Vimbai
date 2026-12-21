# Ownership

This file owns scoped shipment aggregate.

Exact repository placement verified against pinned master line 737; planned design only, not implementation evidence.

# Does not own

This file does not own independent inventory, custody, authorization or financial action outside the stated lane.

# Invariants

Revision 63 source observation at 2187ba166dcc (blob 05a83b31aa9815e329dd4942e877dbdf2506b795): Planned module named on line 737 of the pinned master; no implementation at this path.
Proposed qualified behavior: Pin route, authority and consignment/version context with separate ledger and operational status axes.

Reconciliation rule: Retain immutable scoped shipment identity and revision separately from constituent consignment references.

# Integration

```text
authorized shipment, custody or receipt evidence
   ↓
scoped shipment aggregate
   ↓
qualified transport, stock or commercial consumers
```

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

File-specific proposed acceptance (NotRun): Shipment S1 and S2 both reference stationery consignment C; preserve separate identities and surface inconsistent assignment for owner review.

Proposed acceptance IDs DLX01, DLX05 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** src/shipments/shipment.rs is named in **rust/crates/domains/logistics/LOGISTICS-DESIGN.md**, line 737. No Rust implementation exists at the pinned path.
