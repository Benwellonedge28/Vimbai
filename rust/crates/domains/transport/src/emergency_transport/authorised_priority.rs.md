# Ownership

This file owns authorised priority for Transport `emergency_transport`. Planned Rust target: `src/emergency_transport/authorised_priority.rs`. This is a design contract, not an existing callable interface.

Exact owning design pin: [rust/crates/domains/transport/TRANSPORT-DESIGN.md:2000](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/transport/TRANSPORT-DESIGN.md#L2000).

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Store externally adjudicated civilian priority and expiry only; no medical triage, tactical or routing advice. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

**File-specific invariant:** An ordinary civilian delivery office external urgency-review document pointer is distinct from actual service priority or authorization; no routing, triage or emergency response action.

# Integration

```text
authorized civilian service coordinator and competent reviewers
   ↓
authorised priority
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

See [T125-J](../../TRANSPORT-FLEET-AND-READINESS-ACCEPTANCE-125.md#t125-j) (NotRun). Build the acceptance fixture at this module boundary and isolate its invariant with one positive and one violating assertion. A rejected attempt must leave state and owner receipts unchanged.

**File-specific proposed acceptance (NotRun):** Synthetic ordinary parcel note U@1 has reviewed urgency-document reference; changed U@2 lacks review. Reader marks U@2 pending, no priority decision.

Original acceptance trace: `rust/crates/domains/transport/TRANSPORT-FLEET-AND-READINESS-ACCEPTANCE-125.md#t125-j`. This is design qualification only; execution and owner acceptance remain NotRun.
