# Ownership

This file owns authority-bound disclosure roles.

Exact repository placement verified against pinned master line 742; planned design only, not implementation evidence.

# Does not own

This file does not own independent inventory, custody, authorization or financial action outside the stated lane.

# Invariants

Revision 63 source observation at 2187ba166dcc (blob 05a83b31aa9815e329dd4942e877dbdf2506b795): Planned module named on line 742 of the pinned master; no implementation at this path.
Proposed qualified behavior: Treat holder, carrier, consignee and commercial owner independently; no body/photo access by role label alone.

Reconciliation rule: Bind participant identifiers to explicit versioned shipment roles, not display names.

# Integration

```text
authorized shipment, custody or receipt evidence
   ↓
authority-bound disclosure roles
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

File-specific proposed acceptance (NotRun): Two stationery carriers have the same display name; preserve distinct identifiers and do not merge role histories.

Proposed acceptance IDs DLX09, DLX12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** src/shipments/participants.rs is named in **rust/crates/domains/logistics/LOGISTICS-DESIGN.md**, line 742. No Rust implementation exists at the pinned path.
