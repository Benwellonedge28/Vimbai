<!-- Transport trip completion rate contract; planned design only, no implementation claimed. -->

# Ownership

This file owns trip completion rate for Transport `performance`. Planned Rust target: `src/performance/trip_completion_rate.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, equipment, process or vehicle control, technical procedures, physical handling, custody, stock or financial effects.

# Invariants

Count independently evidenced full completion over qualified eligible occurrences with exclusions visible

# Integration

~~~text
qualified Transport evidence and measurement definitions
   ↓
Transport trip completion rate contract
   ↓
authorized reporting and operations readers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by period, metric edition and verified evidence IDs. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for metric edition, numerator/denominator basis, period and coverage. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Scenario anchor—not runtime evidence: Denominator and incomplete coverage. Out of ten eligible trips, eight have final outcomes, five of those completed, and two are unknown. Report five confirmed completed, eight observed, ten eligible; do not treat missing outcomes as failed or report 5/8 as the final population completion rate. Retain exact units and pinned method. Check the trip completion rate boundary against the named owner proof.
