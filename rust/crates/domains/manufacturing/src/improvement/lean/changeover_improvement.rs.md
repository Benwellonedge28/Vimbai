# Ownership

This file owns changeover improvement for Manufacturing `improvement/lean`. Planned Rust target: `src/improvement/lean/changeover_improvement.rs`. This is a design contract, not an existing callable interface.

Exact repository placement verified against [pinned master](../../../MANUFACTURING-DESIGN.md) line 1887 for `rust/crates/domains/manufacturing/src/improvement/lean/changeover_improvement.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Track submitted administrative scheduling suggestion, no setup procedure or physical parameter changes. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. This contract is administrative software for ordinary civilian goods; no procedures, setpoints, process formulas, tool designs or device actuation are in scope. Every match and write stays within authorized tenant, Book and site scope.

Reconciliation rule: An ordinary stationery production administration suggestion identifies the scheduling record version it comments on, without modifying the underlying schedule or specifying physical setup.

# Integration

```text
qualified civilian administrative workflow observations
   ↓
changeover improvement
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

File-specific proposed acceptance (NotRun): An accepted review of a changeover scheduling note for stationery references revision 4; current schedule revision 5 is untouched and requires separate review.

Case trace: [m133-c](../../../MANUFACTURING-QUALITY-AND-HANDOFFS-ACCEPTANCE-133.md#m133-c).

See [M133-C](../../../MANUFACTURING-QUALITY-AND-HANDOFFS-ACCEPTANCE-133.md#m133-c) (NotRun). Build the acceptance fixture at this module boundary and isolate its invariant with one positive and one violating assertion. A rejected attempt must leave state and owner receipts unchanged.
