<!-- Connection requirements; planned design only, no implementation claimed. -->

# Ownership

This file owns connection requirements for Transport `schedules/planning`. The pinned owner design declares `src/schedules/planning/connection_requirements.rs` at line 883.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Specify minimum qualified transfer wait and compatible facilities; unknown extension is not connection success. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

# Integration

~~~text
service calendar, planner and authorized publisher
   ↓
Connection requirements
   ↓
timetable and dispatch readers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by UTC instant, occurrence key and edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for schedule edition, local service day, offset, occurrence and publication receipt. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Original named scenario: Construct a timetable using a jurisdiction-neutral fixture with an offset transition, one duplicated wall time resolved by declared offset, and a same-day cancellation. Compare identical builds independent of record arrival order. Publication is bound to a committed edition; an unpublished altered timetable never replaces it in public read. Module-only assertion: A 12-minute observed gap does not qualify a versioned 15-minute transfer requirement; absent transfer evidence remains unresolved, not zero wait.
