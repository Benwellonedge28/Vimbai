# Ownership

This file owns vehicle eligibility for Transport `safety/controls`. Planned Rust target: `src/safety/controls/vehicle_eligibility.rs`. This is a design contract, not an existing callable interface.

Exact owning design pin: [rust/crates/domains/transport/TRANSPORT-DESIGN.md:1698](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/transport/TRANSPORT-DESIGN.md#L1698).

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Require matching registration, current qualified release and no active restrictions; show unresolved if missing. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

**File-specific invariant:** An ordinary civilian delivery-office external asset-review document pointer names administrative report edition only, not evaluating vehicle readiness or suitability.

# Integration

```text
competent civilian restriction and incident authorities
   ↓
vehicle eligibility
   ↓
qualified administrative readiness readers
```

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by event identity, effective time and qualified outcome. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for incident or restriction ID, affected resource, scope and disposition. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

See [T125-C](../../../TRANSPORT-FLEET-AND-READINESS-ACCEPTANCE-125.md#t125-c) (NotRun). Build the acceptance fixture at this module boundary and isolate its invariant with one positive and one violating assertion. A rejected attempt must leave state and owner receipts unchanged.

**File-specific proposed acceptance (NotRun):** Synthetic parcel report has external vehicle-review document V1 and missing V2. Reader returns V1 history and V2 unresolved, no driving or dispatch decision.

Original acceptance trace: `rust/crates/domains/transport/TRANSPORT-FLEET-AND-READINESS-ACCEPTANCE-125.md#t125-c`. This is design qualification only; execution and owner acceptance remain NotRun.
