# Ownership

This file owns unique scoped operational leg.

Exact repository placement verified against pinned master line 746; planned design only, not implementation evidence.

# Does not own

This file does not own independent inventory, custody, authorization or financial action outside the stated lane.

# Invariants

Revision 63 source observation at 2187ba166dcc (blob 05a83b31aa9815e329dd4942e877dbdf2506b795): Planned module named on line 746 of the pinned master; no implementation at this path.
Proposed qualified behavior: Use provider namespace, order and source/destination custody roles; retain separate actual timestamps from windows.

Reconciliation rule: Record leg identity separately from parent shipment and externally observed completion.

# Integration

```text
authorized shipment, custody or receipt evidence
   ↓
unique scoped operational leg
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

File-specific proposed acceptance (NotRun): Two office supply legs share origin and destination but have different IDs; a delivery receipt for one never completes the other.

Proposed acceptance IDs DLX05, DLX07 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** src/shipments/itinerary/leg.rs is named in **rust/crates/domains/logistics/LOGISTICS-DESIGN.md**, line 746. No Rust implementation exists at the pinned path.
