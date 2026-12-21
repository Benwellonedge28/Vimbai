# Ownership

This file owns eligible resource assignment.

Exact owning design pin: [rust/crates/domains/transport/TRANSPORT-DESIGN.md:988](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/transport/TRANSPORT-DESIGN.md#L988).

# Does not own

This file does not own independent inventory, custody, authorization or financial action outside the stated lane.

# Invariants

Revision 63 source observation at 2187ba166dcc (blob 2fa01aa130572c9f6ff259171e87680e29e74063): Planned module named on line 988 of the pinned master; no implementation at this path.
Proposed qualified behavior: Prevent conflicting occupancy by durable fence and exact period capacity; use authorized actor and registered vehicle.

**File-specific invariant:** A stationery parcel assignment record captured as administrative metadata retains its source cut and separately supplied review edition; an old candidate note does not establish current dispatch.

# Integration

```text
authorized shipment, custody or receipt evidence
   ↓
eligible resource assignment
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

Proposed acceptance IDs DLX02, DLX11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** src/dispatch/dispatch_assignment.rs is named in **rust/crates/domains/transport/TRANSPORT-DESIGN.md**, line 988. No Rust implementation exists at the pinned path.

**File-specific proposed acceptance (NotRun):** Offline stationery booking report references assignment A@1; current A@2 lacks independent review. Reader retains historical capture and current unresolved, no dispatch.

Original acceptance trace: `DLX11`. This is design qualification only; execution and owner acceptance remain NotRun.
