# Ownership

This file owns authenticated state and weight observations.

Exact repository placement verified against [pinned master](../../TRANSPORT-DESIGN.md) line 1472 for `rust/crates/domains/transport/src/custody/custody_condition.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own independent inventory, custody, authorization or financial action outside the stated lane.

# Invariants

Revision 63 source observation at 2187ba166dcc (blob 2fa01aa130572c9f6ff259171e87680e29e74063): Planned module named on line 1472 of the pinned master; no implementation at this path.
Proposed qualified behavior: Keep condition and seal as independent attributes, uncertain or damaged reported and no assumed clean custody from weight.

Reconciliation rule: An ordinary paper parcel record retains separately reported packaging condition and independently recorded closure condition, never infer condition from mass alone.

# Integration

```text
authorized shipment, custody or receipt evidence
   ↓
authenticated state and weight observations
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

File-specific proposed acceptance (NotRun): Two paper parcels have identical weights but only P1 has a reviewed condition report. Expect P2 condition unknown and no copied report.

Case trace: [PROFILE-ACCEPTANCE.md](../../../../platform/books/PROFILE-ACCEPTANCE.md) / DLX06.

Proposed acceptance IDs DLX06 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** src/custody/custody_condition.rs is named in **rust/crates/domains/transport/TRANSPORT-DESIGN.md**, line 1472. No Rust implementation exists at the pinned path.
