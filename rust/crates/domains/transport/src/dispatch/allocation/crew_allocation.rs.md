# Ownership

This file owns crew allocation for Transport `dispatch/allocation`. Planned Rust target: `src/dispatch/allocation/crew_allocation.rs`. This is a design contract, not an existing callable interface.

Exact owning design pin: [rust/crates/domains/transport/TRANSPORT-DESIGN.md:996](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/transport/TRANSPORT-DESIGN.md#L996).

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Reserve eligible crew group against current availability and exclusive interval; reject missing qualifications. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

**File-specific invariant:** Retain external ordinary parcel service staffing-report metadata and independently reviewed assignment record reference without deciding eligibility or directing personnel.

# Integration

```text
approved demand and qualified resource availability
   ↓
crew allocation
   ↓
trip assignment reader and operations staff
```

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by dated service occurrence, operation and result revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for dispatch action, expected revision, resource ID, owner and result status. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

See [T123-G](../../../TRANSPORT-PLANNING-AND-DISPATCH-ACCEPTANCE-123.md#t123-g) (NotRun). Build the acceptance fixture at this module boundary and isolate its invariant with one positive and one violating assertion. A rejected attempt must leave state and owner receipts unchanged.

**File-specific proposed acceptance (NotRun):** Crew allocation note A references administrative booking edition 1, revision 2 lacks review. Reader retains A@1 only and no personnel assignment follows.

Original acceptance trace: `rust/crates/domains/transport/TRANSPORT-PLANNING-AND-DISPATCH-ACCEPTANCE-123.md#t123-g`. This is design qualification only; execution and owner acceptance remain NotRun.
