<!-- Recurrence requirements; planned design only, no implementation claimed. -->

# Ownership

This file owns recurrence requirements for Purchases `recurring_purchases`. The pinned owner design declares `src/recurring_purchases/recurrence_requirements.rs` at line 834.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Bind authorized cadence, calendar, exception precedence, scope and expiry. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

# Integration

~~~text
qualified schedule and purchase authorities
   ↓
Recurrence requirements
   ↓
Purchases recurrence review
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by series, civil occurrence and edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for series/occurrence ID, approved calendar, exact amounts and scope. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Recurring service and certified work. Expected work/monthly schedule has three dated portions; only two qualified actuals and one buyer acceptance are present. Show scheduled three, observed two, accepted one. Replaying same calendar occurrence cannot create another acquisition. For recurrence requirements, run the following synthetic assertion without contacting real owners or providers: Record an estimate and independently evidenced actual for the same scoped object. Equal numeric values must not elevate the estimate or double-count the qualified result.
