# Ownership

This file owns intelligence / optimisation module boundary for Transport `intelligence/optimisation`. Planned Rust target: `src/intelligence/optimisation/mod.rs`. This is a design contract, not an existing callable interface.

Exact owning design pin: [rust/crates/domains/transport/TRANSPORT-DESIGN.md:2295](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/transport/TRANSPORT-DESIGN.md#L2295).

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `capacity_recommendation.rs`, `dispatch_recommendation.rs`, `fleet_utilisation_recommendation.rs`, `route_recommendation.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

**File-specific invariant:** Expose independent ordinary delivery-office administrative planning review references, capacity-review metadata and recommendation-document status without optimization, routing or dispatch. Direct owner-local child contracts: `capacity_recommendation.rs.md`, `dispatch_recommendation.rs.md`, `fleet_utilisation_recommendation.rs.md`, `route_recommendation.rs.md`.

# Integration

```text
approved aggregate data and advisory result sources
   ↓
intelligence / optimisation module boundary
   ↓
human or governed planner review
```

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by scenario, observation cutoff and result edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for scenario ID, edition, recommendations and qualification state. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

See [T126-H](../../../TRANSPORT-AUTHORITY-AND-RECOVERY-ACCEPTANCE-126.md#t126-h) (NotRun). In isolation, instantiate the boundary against a capability-limited in-memory port and prove importing or registering it performs no domain write.

**File-specific proposed acceptance (NotRun):** Facade receives reviewed document R and missing separate allocation-review record. Reader reports both status classes, no recommended action or driving instruction.

Original acceptance trace: `rust/crates/domains/transport/TRANSPORT-AUTHORITY-AND-RECOVERY-ACCEPTANCE-126.md#t126-h`. This is design qualification only; execution and owner acceptance remain NotRun.
