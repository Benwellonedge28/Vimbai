<!-- Maintenance restriction; planned design only, no implementation claimed. -->

# Ownership

This file owns maintenance restriction for Transport `maintenance/availability`. The pinned owner design declares `src/maintenance/availability/maintenance_restriction.rs` at line 1644.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Apply qualified downtime window without fabricating physical condition or release. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

# Integration

~~~text
Maintenance owner and qualified equipment release evidence
   ↓
Maintenance restriction
   ↓
Transport availability and maintenance planners
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by equipment ID, work revision and effective interval. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for work/hold ID, asset revision, qualified release evidence and status. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Original named scenario: Vehicle configuration V2 has a hold and work-complete record. V1 inspection and a V2 work receipt are insufficient to clear it. Independently qualified V2 release with correct restriction link removes only that hold. A separate open restriction keeps operational readiness false. Module-only assertion: Store a maintenance downtime interval from 10:00 to 12:00 at its specified edition, while inspection status stays unknown; the interval ending does not certify a physical release.
