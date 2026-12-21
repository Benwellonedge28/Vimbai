# Ownership

This file owns return to service for Manufacturing `maintenance_coordination`. Planned Rust target: `src/maintenance_coordination/return_to_service.rs`. This is a design contract, not an existing callable interface.

Exact repository placement verified against [pinned master](../../MANUFACTURING-DESIGN.md) line 1504 for `rust/crates/domains/manufacturing/src/maintenance_coordination/return_to_service.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Require independent competent release and no unresolved hold on same scope/version. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. This contract is administrative software for ordinary civilian goods; no procedures, setpoints, process formulas, tool designs or device actuation are in scope. Every match and write stays within authorized tenant, Book and site scope.

Reconciliation rule: Manufacturing reads an externally issued administrative release record for ordinary stationery equipment; recording it does not release, operate or change equipment conditions.

# Integration

```text
competent civilian maintenance evidence
   ↓
return to service
   ↓
administrative scheduling records
```

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by resource and approved effective review edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for equipment, window and qualified independent restriction/release refs. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

File-specific proposed acceptance (NotRun): Release reference R1 for ordinary stationery asset A is recorded against old edition 1 while current edition 2 is unresolved; expect administrative reference retained but current qualification unknown.

Case trace: [m133-b](../../MANUFACTURING-QUALITY-AND-HANDOFFS-ACCEPTANCE-133.md#m133-b).

See [M133-B](../../MANUFACTURING-QUALITY-AND-HANDOFFS-ACCEPTANCE-133.md#m133-b) (NotRun). Build the acceptance fixture at this module boundary and isolate its invariant with one positive and one violating assertion. A rejected attempt must leave state and owner receipts unchanged.
