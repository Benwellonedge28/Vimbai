# Ownership

This file owns manifested item portion.

Exact repository placement verified against pinned master line 1270; planned design only, not implementation evidence.

# Does not own

This file does not own independent inventory, custody, authorization or financial action outside the stated lane.

# Invariants

Revision 63 source observation at 2187ba166dcc (blob 2fa01aa130572c9f6ff259171e87680e29e74063): Planned module named on line 1270 of the pinned master; no implementation at this path.
Proposed qualified behavior: Keep exact units/IDs across legs with explicit source coverage and ownership separate from custody.

Reconciliation rule: Preserve exact consignment and item-line identities and unit-labelled reported portions independently of shipment and custody status; matching labels or totals do not prove the same line.

# Integration

```text
authorized shipment, custody or receipt evidence
   ↓
manifested item portion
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

File-specific proposed acceptance (NotRun): Two synthetic stationery consignments report equal paper quantities using different item-line IDs; the read preserves both distinct references and infers no custody or delivery.

Proposed acceptance IDs DLX05, DLX09, DLX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** src/freight/consignments/consignment_item.rs is named in **rust/crates/domains/transport/TRANSPORT-DESIGN.md**, line 1270. No Rust implementation exists at the pinned path.
