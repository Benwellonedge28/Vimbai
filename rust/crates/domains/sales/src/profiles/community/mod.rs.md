# Ownership

This file owns profiles / community module boundary for Sales `profiles/community`. Planned Rust target: `src/profiles/community/mod.rs`. This is a design contract, not an existing callable interface.


Exact planned placement: [pinned master](../../../SALES-DESIGN.md) at source line 735; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `collective_sales.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

Reconciliation rule: Community facade exposes collective sales record projection and preserves separate collective and individual sale references.

# Integration

```text
Book authority and approved capability declarations
   ↓
profiles / community module boundary
   ↓
shared user-facing Sales workflow
```

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by profile and Book scope with explicit effective edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for profile/edition, capability, scope, defaults and validation result. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

File-specific acceptance (NotRun): Load Community facade with collective sale C and individual sale I of equal amounts; collection exposes C separately and no duplication of I.

See [S128-D](../../../SALES-CHANNELS-AND-PROFILES-ACCEPTANCE-128.md#s128-d) (NotRun). In isolation, instantiate the boundary against a capability-limited in-memory port and prove importing or registering it performs no domain write.
