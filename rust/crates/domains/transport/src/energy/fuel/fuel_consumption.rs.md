# Ownership

This file owns fuel consumption for Transport `energy/fuel`. Planned Rust target: `src/energy/fuel/fuel_consumption.rs`. This is a design contract, not an existing callable interface.

Exact owning design pin: [rust/crates/domains/transport/TRANSPORT-DESIGN.md:1590](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/transport/TRANSPORT-DESIGN.md#L1590).

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Calculate net measured quantities from like units, leaving counter gaps unresolved. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

**File-specific invariant:** An ordinary delivery office fuel-expense usage-report summary stores independently reviewed aggregate quantity and explicitly stated unit only, with no fuel planning, vehicle settings or driving advice.

# Integration

```text
qualified meter, purchase and stock issue evidence
   ↓
fuel consumption
   ↓
fleet cost/resource readers
```

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by session, observed sequence and evidence revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for vehicle/session, measurement basis, unit, source revision and receipt kind. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

See [T125-F](../../../TRANSPORT-FLEET-AND-READINESS-ACCEPTANCE-125.md#t125-f) (NotRun). Build the acceptance fixture at this module boundary and isolate its invariant with one positive and one violating assertion. A rejected attempt must leave state and owner receipts unchanged.

**File-specific proposed acceptance (NotRun):** Two external office delivery expense reports carry aggregate fuel-usage record references; one has no stated unit. Reader reports known value and unresolved second record without inferring a total or operating advice.

Original acceptance trace: `rust/crates/domains/transport/TRANSPORT-FLEET-AND-READINESS-ACCEPTANCE-125.md#t125-f`. This is design qualification only; execution and owner acceptance remain NotRun.
