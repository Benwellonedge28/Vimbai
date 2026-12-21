# Ownership

This file owns emergency transport module boundary for Transport `emergency_transport`. Planned Rust target: `src/emergency_transport/mod.rs`. This is a design contract, not an existing callable interface.

Exact owning design pin: [rust/crates/domains/transport/TRANSPORT-DESIGN.md:1998](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/transport/TRANSPORT-DESIGN.md#L1998).

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `authorised_priority.rs`, `completion_evidence.rs`, `destination_reference.rs`, `emergency_request_reference.rs`, `handover_reference.rs`, `operational_coordination.rs`, `resource_assignment.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

**File-specific invariant:** Compose only externally supplied ordinary civilian emergency-service administrative document references and independent reported review statuses without routing, prioritization or dispatch guidance. Direct owner-local child contracts: `authorised_priority.rs.md`, `completion_evidence.rs.md`, `destination_reference.rs.md`, `emergency_request_reference.rs.md`, `handover_reference.rs.md`, `operational_coordination.rs.md`, `resource_assignment.rs.md`.

# Integration

```text
authorized civilian service coordinator and competent reviewers
   ↓
emergency transport module boundary
   ↓
restricted records and administrative audit
```

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by request ID and accepted revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for opaque request ID, authorization scope, receipt kind and qualified administrative state. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

See [T125-J](../../TRANSPORT-FLEET-AND-READINESS-ACCEPTANCE-125.md#t125-j) (NotRun). In isolation, instantiate the boundary against a capability-limited in-memory port and prove importing or registering it performs no domain write.

**File-specific proposed acceptance (NotRun):** Reader shows reported request document and independently issued response metadata missing. Returns unresolved report status, no contact, planning or transport.

Original acceptance trace: `rust/crates/domains/transport/TRANSPORT-FLEET-AND-READINESS-ACCEPTANCE-125.md#t125-j`. This is design qualification only; execution and owner acceptance remain NotRun.
