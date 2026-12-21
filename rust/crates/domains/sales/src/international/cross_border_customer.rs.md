# Ownership

This file owns cross border customer for Sales `international`. Planned Rust target: `src/international/cross_border_customer.rs`. This is a design contract, not an existing callable interface.

Exact repository placement verified against pinned master line 1545; planned design only, not implementation evidence.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Bind verified buyer role and data access scope; geography alone not customer eligibility. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

Reconciliation rule: Geography is descriptive and does not prove buyer-role or eligibility evidence.

# Integration

```text
qualified border, taxation and commercial evidence owners
   ↓
cross border customer
   ↓
restricted international order readers
```

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by jurisdiction scope and authority effective edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for jurisdiction/version, qualified refs, exact currencies and status. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

File-specific proposed acceptance (NotRun): Two ordinary retail customers have same country, one lacks current buyer-role evidence; qualify only record with verified owner reference.

See [S128-F](../../SALES-CHANNELS-AND-PROFILES-ACCEPTANCE-128.md#s128-f) (NotRun). Build the acceptance fixture at this module boundary and isolate its invariant with one positive and one violating assertion. A rejected attempt must leave state and owner receipts unchanged.
