# Ownership

This file owns exclusive or policy-permitted capacity.

Exact owning design pin: [rust/crates/domains/transport/TRANSPORT-DESIGN.md:994](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/transport/TRANSPORT-DESIGN.md#L994).

# Does not own

This file does not own independent inventory, custody, authorization or financial action outside the stated lane.

# Invariants

Revision 63 source observation at 2187ba166dcc (blob 2fa01aa130572c9f6ff259171e87680e29e74063): Planned module named on line 994 of the pinned master; no implementation at this path.
Proposed qualified behavior: Check against current authoritative capacity/availability for exact period/range, reject stale/competing assignments.

**File-specific invariant:** An ordinary delivery office vehicle-booking administrative report retains independently recorded assignment receipt metadata exact to original scope; reading does not reserve, assign or operate a vehicle.

# Integration

```text
authorized shipment, custody or receipt evidence
   ↓
exclusive or policy-permitted capacity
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

Proposed acceptance IDs DLX02 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** src/dispatch/allocation/vehicle_allocation.rs is named in **rust/crates/domains/transport/TRANSPORT-DESIGN.md**, line 994. No Rust implementation exists at the pinned path.

**File-specific proposed acceptance (NotRun):** Two administrative parcel-booking reports reference same external reservation ID. Reader preserves one owner receipt and one unresolved conflict report without claiming a second allocation.

Original acceptance trace: `DLX02`. This is design qualification only; execution and owner acceptance remain NotRun.
