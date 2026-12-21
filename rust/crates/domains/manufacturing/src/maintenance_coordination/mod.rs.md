# Ownership

This file owns maintenance coordination module boundary for Manufacturing `maintenance_coordination`. Planned Rust target: `src/maintenance_coordination/mod.rs`. This is a design contract, not an existing callable interface.

Exact repository placement verified against [pinned master](../../MANUFACTURING-DESIGN.md) line 1496 for `rust/crates/domains/manufacturing/src/maintenance_coordination/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `availability_evidence.rs`, `breakdown_notification.rs`, `condition_evidence.rs`, `equipment_reference.rs`, `maintenance_request.rs`, `maintenance_window.rs`, `production_interruption.rs`, `return_to_service.rs`, `scheduling_impact.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. This contract is administrative software for ordinary civilian goods; no procedures, setpoints, process formulas, tool designs or device actuation are in scope. Every match and write stays within authorized tenant, Book and site scope.

Reconciliation rule: Expose read-only stationery administrative maintenance window, reported interruption and separately issued return evidence status without machine operation.

Exact direct planned child contracts: `availability_evidence.rs.md`, `breakdown_notification.rs.md`, `condition_evidence.rs.md`, `equipment_reference.rs.md`, `maintenance_request.rs.md`, `maintenance_window.rs.md`, `production_interruption.rs.md`, `return_to_service.rs.md`, `scheduling_impact.rs.md`.

# Integration

```text
competent civilian maintenance evidence
   ↓
maintenance coordination module boundary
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

File-specific proposed acceptance (NotRun): Facade displays an interrupted paper-goods schedule and an old return-to-service document; current release state remains unresolved, schedule receipt unchanged.

Case trace: [m133-b](../../MANUFACTURING-QUALITY-AND-HANDOFFS-ACCEPTANCE-133.md#m133-b).

See [M133-B](../../MANUFACTURING-QUALITY-AND-HANDOFFS-ACCEPTANCE-133.md#m133-b) (NotRun). In isolation, instantiate the boundary against a capability-limited in-memory port and prove importing or registering it performs no domain write.
