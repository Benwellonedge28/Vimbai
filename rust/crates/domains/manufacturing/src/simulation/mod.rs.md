# Ownership

This file owns simulation module boundary for Manufacturing `simulation`. Planned Rust target: `src/simulation/mod.rs`. This is a design contract, not an existing callable interface.

Exact owning design pin: [rust/crates/domains/manufacturing/MANUFACTURING-DESIGN.md:1926](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/manufacturing/MANUFACTURING-DESIGN.md#L1926).

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `assumptions.rs`, `capacity_model.rs`, `comparison.rs`, `demand_scenario.rs`, `disruption_model.rs`, `material_flow_model.rs`, `production_model.rs`, `resource_scenario.rs`, `results.rs`, `scenario.rs`, `simulation_request.rs`, `validation.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. This contract is administrative software for ordinary civilian goods; no procedures, setpoints, process formulas, tool designs or device actuation are in scope. Every match and write stays within authorized tenant, Book and site scope.

**File-specific invariant:** Compose independently supplied ordinary stationery hypothetical work-calendar, inventory-report and demand-scenario metadata without production simulations or optimizing physical process. Direct owner-local child contracts: `assumptions.rs.md`, `capacity_model.rs.md`, `comparison.rs.md`, `demand_scenario.rs.md`, `disruption_model.rs.md`, `material_flow_model.rs.md`, `production_model.rs.md`, `resource_scenario.rs.md`, `results.rs.md`, `scenario.rs.md`, `simulation_request.rs.md`, `validation.rs.md`.

# Integration

```text
authorized synthetic administrative scenarios and read-only capacity facts
   ↓
simulation module boundary
   ↓
human advisory readers
```

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by scenario edition and qualified result revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for scenario, synthetic premise, allowed record states and coverage. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

See [M133-E](../../MANUFACTURING-QUALITY-AND-HANDOFFS-ACCEPTANCE-133.md#m133-e) (NotRun). In isolation, instantiate the boundary against a capability-limited in-memory port and prove importing or registering it performs no domain write.

**File-specific proposed acceptance (NotRun):** Two administrative scenarios contain separately identified report assumptions; actual work ledger remains unchanged and neither simulation result is treated as evidence of output.

Original acceptance trace: `rust/crates/domains/manufacturing/MANUFACTURING-QUALITY-AND-HANDOFFS-ACCEPTANCE-133.md#m133-e`. This is design qualification only; execution and owner acceptance remain NotRun.
