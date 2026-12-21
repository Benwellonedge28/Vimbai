# Ownership

This file owns kanban for Manufacturing `improvement/lean`. Planned Rust target: `src/improvement/lean/kanban.rs`. This is a design contract, not an existing callable interface.


Exact planned placement: [pinned master](../../../MANUFACTURING-DESIGN.md) at source line 1886; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Track approved administrative signal and reviewed workflow outcomes without acting on equipment. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. This contract is administrative software for ordinary civilian goods; no procedures, setpoints, process formulas, tool designs or device actuation are in scope. Every match and write stays within authorized tenant, Book and site scope.

Reconciliation rule: Administrative kanban card is a record of a replenishment request, not stock or production approval.

# Integration

```text
qualified civilian administrative workflow observations
   ↓
kanban
   ↓
approved workflow reviewers
```

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by baseline and approved observation revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for scope, baseline and observed aggregate compared versions. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

File-specific acceptance (NotRun): Read card K for 5 gift boxes with no receipt; display requested 5 and no confirmed inventory quantity.

See [M133-C](../../../MANUFACTURING-QUALITY-AND-HANDOFFS-ACCEPTANCE-133.md#m133-c) (NotRun). Build the acceptance fixture at this module boundary and isolate its invariant with one positive and one violating assertion. A rejected attempt must leave state and owner receipts unchanged.
