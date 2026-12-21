# Ownership

This file owns production / hybrid module boundary for Manufacturing `production/hybrid`. Planned Rust target: `src/production/hybrid/mod.rs`. This is a design contract, not an existing callable interface.

Exact repository placement verified against [pinned master](../../../MANUFACTURING-DESIGN.md) line 1200 for `rust/crates/domains/manufacturing/src/production/hybrid/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `composition.rs`, `coordination.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. This contract is administrative software for ordinary civilian goods; no procedures, setpoints, process formulas, tool designs or device actuation are in scope. Every match and write stays within authorized tenant, Book and site scope.

Reconciliation rule: Facade composes ordinary stationery work-record grouping and coordination notes by pinned editions, without physical processing instructions.

Exact direct planned child contracts: `composition.rs.md`, `coordination.rs.md`.

# Integration

```text
qualified ordinary civilian job status and opaque refs
   ↓
production / hybrid module boundary
   ↓
work record and outcome reconciliation readers
```

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by job scope and committed occurrence revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for administrative job, status, scope, qualified receipt and time only. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

File-specific proposed acceptance (NotRun): Group H references record A revision 1, while coordination note C references A revision 2. Reader returns both editions and marks coordination mismatch without coalescing them.

Case trace: [m133-g](../../../MANUFACTURING-QUALITY-AND-HANDOFFS-ACCEPTANCE-133.md#m133-g).

See [M133-G](../../../MANUFACTURING-QUALITY-AND-HANDOFFS-ACCEPTANCE-133.md#m133-g) (NotRun). In isolation, instantiate the boundary against a capability-limited in-memory port and prove importing or registering it performs no domain write.
