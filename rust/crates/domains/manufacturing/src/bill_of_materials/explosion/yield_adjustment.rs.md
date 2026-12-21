# Ownership

This file owns yield adjustment for Manufacturing `bill_of_materials/explosion`. Planned Rust target: `src/bill_of_materials/explosion/yield_adjustment.rs`. This is a design contract, not an existing callable interface.

Exact owning design pin: [rust/crates/domains/manufacturing/MANUFACTURING-DESIGN.md:614](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/manufacturing/MANUFACTURING-DESIGN.md#L614).

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Use externally qualified planning yield reference for conventional inventory estimation, not improve physical process. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. This contract is administrative software for ordinary civilian goods; no procedures, setpoints, process formulas, tool designs or device actuation are in scope. Every match and write stays within authorized tenant, Book and site scope.

**File-specific invariant:** The ordinary stationery inventory-estimate report retains externally authored planning review-document reference and exact source version only, not physical yield model or techniques for improving production.

# Integration

```text
approved ordinary component metadata owners
   ↓
yield adjustment
   ↓
inventory and administrative planning
```

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by product edition and component occurrence. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for civil product edition, scoped component ref, exact amount/unit and validity. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

See [M132-F](../../../MANUFACTURING-PLANNING-AND-EXECUTION-ACCEPTANCE-132.md#m132-f) (NotRun). Build the acceptance fixture at this module boundary and isolate its invariant with one positive and one violating assertion. A rejected attempt must leave state and owner receipts unchanged.

**File-specific proposed acceptance (NotRun):** A fictional planning worksheet Y references reviewed document Y1; Y2 amended without review. Reader marks Y2 incomplete and does not compute or recommend physical yield.

Original acceptance trace: `rust/crates/domains/manufacturing/MANUFACTURING-PLANNING-AND-EXECUTION-ACCEPTANCE-132.md#m132-f`. This is design qualification only; execution and owner acceptance remain NotRun.
