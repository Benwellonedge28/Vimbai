# Ownership

This file owns profiles / hybrid module boundary for Manufacturing `profiles/hybrid`. Planned Rust target: `src/profiles/hybrid/mod.rs`. This is a design contract, not an existing callable interface.

Exact repository placement verified against pinned master line 523; planned design only, not implementation evidence.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `composition.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. This contract is administrative software for ordinary civilian goods; no procedures, setpoints, process formulas, tool designs or device actuation are in scope. Every match and write stays within authorized tenant, Book and site scope.

Reconciliation rule: Expose only opaque composition-profile descriptors with immutable identity and edition; profile membership does not define any production steps or establish execution evidence. Exact direct child interfaces: composition.rs.

# Integration

```text
approved Book capabilities and civilian administrative configuration
   ↓
profiles / hybrid module boundary
   ↓
shared Manufacturing record ports
```

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by Book and approved profile effective revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for profile, site, Book, capability and authority edition. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic stationery product classification profiles have the same display label but different composition reference identifiers; both survive import and no production record changes.

See [M133-C](../../../MANUFACTURING-QUALITY-AND-HANDOFFS-ACCEPTANCE-133.md#m133-c) (NotRun). In isolation, instantiate the boundary against a capability-limited in-memory port and prove importing or registering it performs no domain write.
