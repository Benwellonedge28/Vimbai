# Ownership

This file owns specialised handling for Transport `modes/carriage`. Planned Rust target: `src/modes/carriage/specialised_handling.rs`. This is a design contract, not an existing callable interface.

Exact owning design pin: [rust/crates/domains/transport/TRANSPORT-DESIGN.md:538](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/transport/TRANSPORT-DESIGN.md#L538).

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Reference externally qualified handling categories and applicable restrictions; no physical handling procedure or approval inference. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

**File-specific invariant:** An ordinary civilian parcel profile administrative document reference identifies opaque review metadata only, never cargo procedures, handling limits or physical directions.

# Integration

```text
approved profile/configuration owner
   ↓
specialised handling
   ↓
service planner and validator
```

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by mode ID, effective time and edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for mode ID, configuration edition, capability and constraint status. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

See [T123-B](../../../TRANSPORT-PLANNING-AND-DISPATCH-ACCEPTANCE-123.md#t123-b) (NotRun). Build the acceptance fixture at this module boundary and isolate its invariant with one positive and one violating assertion. A rejected attempt must leave state and owner receipts unchanged.

**File-specific proposed acceptance (NotRun):** Fictional ordinary parcel profile document H@1 externally reviewed, H@2 pending. Reader reports metadata statuses only and rejects physical detail fields.

Original acceptance trace: `rust/crates/domains/transport/TRANSPORT-PLANNING-AND-DISPATCH-ACCEPTANCE-123.md#t123-b`. This is design qualification only; execution and owner acceptance remain NotRun.
