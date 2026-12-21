# Ownership

This file owns compatibility validation for Transport `cargo/regulated_cargo`. Planned Rust target: `src/cargo/regulated_cargo/compatibility_validation.rs`. This is a design contract, not an existing callable interface.

Exact owning design pin: [rust/crates/domains/transport/TRANSPORT-DESIGN.md:1334](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/transport/TRANSPORT-DESIGN.md#L1334).

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Require owner-confirmed compatibility for each applicable scope; missing or stale evidence blocks acceptance. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

**File-specific invariant:** Only externally supplied administrative document ID and independent review status are recorded, not material compatibility, handling calculations or cargo approval.

# Integration

```text
consignor and qualified cargo evidence owners
   ↓
compatibility validation
   ↓
shipment and custody readers
```

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by scope, line ID and qualified revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for cargo line ID, class edition, quantity/unit, condition and accepted disposition. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

See [T124-D](../../../TRANSPORT-PASSENGER-AND-FREIGHT-ACCEPTANCE-124.md#t124-d) (NotRun). Build the acceptance fixture at this module boundary and isolate its invariant with one positive and one violating assertion. A rejected attempt must leave state and owner receipts unchanged.

**File-specific proposed acceptance (NotRun):** Synthetic parcel-document K@1 reviewed, K@2 changed and no review. Reader preserves prior metadata and current unresolved, rejects raw compatibility payload.

Original acceptance trace: `rust/crates/domains/transport/TRANSPORT-PASSENGER-AND-FREIGHT-ACCEPTANCE-124.md#t124-d`. This is design qualification only; execution and owner acceptance remain NotRun.
