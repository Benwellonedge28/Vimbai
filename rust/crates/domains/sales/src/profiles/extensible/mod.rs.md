# Ownership

This file owns profiles / extensible module boundary for Sales `profiles/extensible`. Planned Rust target: `src/profiles/extensible/mod.rs`. This is a design contract, not an existing callable interface.


Exact planned placement: [pinned master](../../../SALES-DESIGN.md) at source line 749; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `profile_binding.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

Reconciliation rule: Extensible profile facade exposes versioned profile binding metadata without choosing an unknown profile fallback.

# Integration

```text
Book authority and approved capability declarations
   ↓
profiles / extensible module boundary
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

File-specific acceptance (NotRun): Read registered extension profile X:2 and unsupported Y; X:2 displays linked existing record, Y reports unsupported profile and no created sales record.

See [S128-D](../../../SALES-CHANNELS-AND-PROFILES-ACCEPTANCE-128.md#s128-d) (NotRun). In isolation, instantiate the boundary against a capability-limited in-memory port and prove importing or registering it performs no domain write.
