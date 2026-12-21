# Ownership

This file owns requirements for Purchases `profiles/household`. Planned Rust target: `src/profiles/household/requirements.rs`. This is a design contract, not an existing callable interface.


Exact planned placement: [pinned master](../../../PURCHASES-DESIGN.md) at source line 569; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Keep household/local data under explicit owner grants and avoid force-fitting formal supplier registration. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

Reconciliation rule: Household profile accepts minimal local merchant labels without manufacturing formal supplier registration or rewriting existing receipts.

# Integration

```text
authorized Book, users and configured capability owners
   ↓
requirements
   ↓
universal Purchases workflows
```

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by Book, profile and qualified effective edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for profile edition, scope, capabilities and authorization status. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

File-specific acceptance (NotRun): Record household stationery receipt with display merchant Mall and no legal supplier ID; keep Mall as label and legal supplier ID absent, no registration record created.

See [P131-I](../../../PURCHASES-OWNER-HANDOFFS-ACCEPTANCE-131.md#p131-i) (NotRun). Build the acceptance fixture at this module boundary and isolate its invariant with one positive and one violating assertion. A rejected attempt must leave state and owner receipts unchanged.
