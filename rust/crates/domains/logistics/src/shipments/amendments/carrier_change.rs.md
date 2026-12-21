# Ownership

This file owns fenced assignment successor.

Exact repository placement verified against pinned master line 766; planned design only, not implementation evidence.

# Does not own

This file does not own independent inventory, custody, authorization or financial action outside the stated lane.

# Invariants

Revision 63 source observation at 2187ba166dcc (blob 05a83b31aa9815e329dd4942e877dbdf2506b795): Planned module named on line 766 of the pinned master; no implementation at this path.
Proposed qualified behavior: Preserve historical carrier namespace and receipt links; a new actor requires independent permission and scoped version.

Reconciliation rule: Preserve previous carrier reference and exact proposed amendment edition; do not silently replace accepted assignment.

# Integration

```text
authorized shipment, custody or receipt evidence
   ↓
fenced assignment successor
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

File-specific proposed acceptance (NotRun): A stationery shipment has carrier reference C1 in edition A and C2 in proposed B; retain C1 historical record until owner accepts B.

Proposed acceptance IDs DLX05, DLX11, DLX14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** src/shipments/amendments/carrier_change.rs is named in **rust/crates/domains/logistics/LOGISTICS-DESIGN.md**, line 766. No Rust implementation exists at the pinned path.
