# Ownership

This file owns qualified per-leg partition.

Exact repository placement verified against pinned master line 768; planned design only, not implementation evidence.

# Does not own

This file does not own independent inventory, custody, authorization or financial action outside the stated lane.

# Invariants

Revision 63 source observation at 2187ba166dcc (blob 05a83b31aa9815e329dd4942e877dbdf2506b795): Planned module named on line 768 of the pinned master; no implementation at this path.
Proposed qualified behavior: Version source and child lineage, compare sector and exact amount/unit. Do not copy a receipt from one child to another.

Reconciliation rule: Retain lineage between original declared quantity and separately attested child records; no new physical movement.

# Integration

```text
authorized shipment, custody or receipt evidence
   ↓
qualified per-leg partition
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

File-specific proposed acceptance (NotRun): A paper shipment declares ten cartons, child descriptions list six and four; retain the original and do not imply delivery of ten cartons.

Proposed acceptance IDs DLX05, DLX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** src/shipments/split.rs is named in **rust/crates/domains/logistics/LOGISTICS-DESIGN.md**, line 768. No Rust implementation exists at the pinned path.
