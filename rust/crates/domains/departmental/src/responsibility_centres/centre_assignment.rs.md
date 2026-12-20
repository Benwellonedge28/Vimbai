<!-- Centre assignment; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped centre assignment boundary. Bind department and typed centre with authorized allocation basis and dates, without automatic journal entries.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Bind department and typed centre with authorized allocation basis and dates, without automatic journal entries. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Authority assigned for one purpose, action and effective version cannot confer unrelated rights. Every match and write stays within authorized tenant, Book and organizational scope.

# Integration

~~~text
governed roles and qualified dimensions
   ↓
Centre assignment
   ↓
centre identity and responsibility projections
~~~

# Scalability

No semantic limit is imposed on valid Departmental records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by centre ID and approved edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for centre type, scope, owning roles and revision. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent. Retain the source edition and the qualification state in distinct fields; never infer qualification from field presence.

# Testing

**Proposed; NotRun.** Exercise a qualified centre assignment record followed by a minimal counterexample violating this rule: Bind department and typed centre with authorized allocation basis and dates, without automatic journal entries. Assert changed references only on the allowed branch and no extra owner effects after replay.
