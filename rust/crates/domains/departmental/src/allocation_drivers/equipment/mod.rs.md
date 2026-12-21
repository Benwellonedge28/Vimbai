# Ownership

This file owns allocation drivers / equipment module boundary for Departmental `allocation_drivers/equipment`. Planned Rust target: `src/allocation_drivers/equipment/mod.rs`. This is a design contract, not an existing callable interface.

Exact repository placement verified against pinned master line 1679; planned design only, not implementation evidence.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `equipment_usage.rs`, `machine_hours.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Authority assigned for one purpose, action and effective version cannot confer unrelated rights. Every match and write stays within authorized tenant, Book and organizational scope.

Reconciliation rule: The facade exposes independent equipment usage and machine-hours descriptors at their recorded cuts. Importing either descriptor is inert and does not validate any physical operation or allocate costs.

# Integration

```text
qualified measurement authorities and Costing rules
   ↓
allocation drivers / equipment module boundary
   ↓
authorized Costing inputs and accountability review
```

# Scalability

No semantic limit is imposed on valid Departmental records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by driver scope and evidence version. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for driver kind/version, compatible exact measure and coverage. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

File-specific proposed acceptance (NotRun): Supply a synthetic equipment-use record EQ-1 with revision 4, and an independent machine-hours descriptor with no observation reference. Keep the equipment-use reference readable, the hours observation absent, and emit no allocation or equipment action.

See [D134-F](../../../DEPARTMENTAL-STRUCTURE-AND-AUTHORITY-ACCEPTANCE-134.md#d134-f) (NotRun). In isolation, instantiate the boundary against a capability-limited in-memory port and prove importing or registering it performs no domain write.
