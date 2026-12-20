<!-- Withdrawal; planned design only, no implementation claimed. -->

# Ownership

This file owns withdrawal for Transport `vehicles/lifecycle`. The pinned owner design declares `src/vehicles/lifecycle/withdrawal.rs` at line 715.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Honor qualified hold immediately at its effective time and flag affected future allocations without rewriting performed trips. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

# Integration

~~~text
qualified registrars, equipment and Assets owners
   ↓
Withdrawal
   ↓
fleet and dispatch readers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by vehicle ID and governing revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for vehicle ID, configuration edition, authority validity and allocation state. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Original named scenario: Two tenant-scoped vehicles have the same display identifier but distinct verified IDs. Reassign one under current expected revision and leave prior membership intact; second concurrent reassignment cannot overwrite the winner. A registration, asset link or accounting disposal cannot grant readiness. Module-only assertion: Retain temporary withdrawal separately from permanent retirement; availability stays suspended only within the qualified effective interval.
