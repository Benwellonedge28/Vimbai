# Ownership

This file owns concurrency module boundary for Transport `concurrency`. Planned Rust target: `src/concurrency/mod.rs`. This is a design contract, not an existing callable interface.

Exact repository placement verified against [pinned master](../../TRANSPORT-DESIGN.md) line 2596 for `rust/crates/domains/transport/src/concurrency/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `capacity_conflict.rs`, `concurrency_verification.rs`, `conditional_update.rs`, `custody_conflict.rs`, `dispatch_conflict.rs`, `driver_assignment_conflict.rs`, `expected_revision.rs`, `fencing_binding.rs`, `reservation_conflict.rs`, `ticket_redemption_conflict.rs`, `vehicle_assignment_conflict.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

Reconciliation rule: Expose administrative record conflict and revision metadata for ordinary stationery delivery records; no effect, dispatch, custody transfer or ticket execution arises from import.

Exact direct planned child contracts: `capacity_conflict.rs.md`, `concurrency_verification.rs.md`, `conditional_update.rs.md`, `custody_conflict.rs.md`, `dispatch_conflict.rs.md`, `driver_assignment_conflict.rs.md`, `expected_revision.rs.md`, `fencing_binding.rs.md`, `reservation_conflict.rs.md`, `ticket_redemption_conflict.rs.md`, `vehicle_assignment_conflict.rs.md`.

# Integration

```text
qualified writers and storage owner
   ↓
concurrency module boundary
   ↓
reservation and assignment authorities
```

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by accepted commit order per resource, never network arrival. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for scoped resource, expected revision, writer epoch, interval and disposition. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

File-specific proposed acceptance (NotRun): Two ordinary consignment metadata reports share an ID but differ in edition. Reader reports conflict and leaves existing accepted record unchanged.

Case trace: [t123-g](../../TRANSPORT-PLANNING-AND-DISPATCH-ACCEPTANCE-123.md#t123-g).

See [T123-G](../../TRANSPORT-PLANNING-AND-DISPATCH-ACCEPTANCE-123.md#t123-g) (NotRun). In isolation, instantiate the boundary against a capability-limited in-memory port and prove importing or registering it performs no domain write.
