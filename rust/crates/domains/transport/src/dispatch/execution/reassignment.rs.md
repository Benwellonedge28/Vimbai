# Ownership

This file owns guarded resource successor.

Exact owning design pin: [rust/crates/domains/transport/TRANSPORT-DESIGN.md:1005](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/transport/TRANSPORT-DESIGN.md#L1005).

# Does not own

This file does not own independent inventory, custody, authorization or financial action outside the stated lane.

# Invariants

Revision 63 source observation at 2187ba166dcc (blob 2fa01aa130572c9f6ff259171e87680e29e74063): Planned module named on line 1005 of the pinned master; no implementation at this path.
Proposed qualified behavior: Account for occupied trip, prior custody and current scope; cannot authorize new actor from expired old assignment.

**File-specific invariant:** An externally authored ordinary parcel reassignment report references original and new administrative assignment editions independently, never performs routing or reassignment.

# Integration

```text
authorized shipment, custody or receipt evidence
   ↓
guarded resource successor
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

Proposed acceptance IDs DLX05, DLX11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** src/dispatch/execution/reassignment.rs is named in **rust/crates/domains/transport/TRANSPORT-DESIGN.md**, line 1005. No Rust implementation exists at the pinned path.

**File-specific proposed acceptance (NotRun):** Two delivery legs share a displayed tracking number but have independent provider namespaces. Reported reassignment on leg L1 remains attached to L1, no change to L2.

Original acceptance trace: `DLX05`. This is design qualification only; execution and owner acceptance remain NotRun.
