# Ownership

This file owns planned and verified milestone identities.

Exact repository placement verified against pinned master line 747; planned design only, not implementation evidence.

# Does not own

This file does not own independent inventory, custody, authorization or financial action outside the stated lane.

# Invariants

Revision 63 source observation at 2187ba166dcc (blob 05a83b31aa9815e329dd4942e877dbdf2506b795): Planned module named on line 747 of the pinned master; no implementation at this path.
Proposed qualified behavior: Distinguish expected and observed milestones, attach exact consignment revision and predecessor proofs.

Reconciliation rule: Keep actual milestone evidence distinct from scheduled times and revised forecasts.

# Integration

```text
authorized shipment, custody or receipt evidence
   ↓
planned and verified milestone identities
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

File-specific proposed acceptance (NotRun): A stationery delivery is scheduled Monday and an observed receipt arrives Tuesday; retain both without marking Monday completed.

Proposed acceptance IDs DLX03, DLX07 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** src/shipments/itinerary/milestone.rs is named in **rust/crates/domains/logistics/LOGISTICS-DESIGN.md**, line 747. No Rust implementation exists at the pinned path.
