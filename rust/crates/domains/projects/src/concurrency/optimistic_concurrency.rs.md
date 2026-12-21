<!-- Optimistic concurrency; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `concurrency::optimistic_concurrency` boundary under Projects. Recompare expected revision at commit; stale writes return the current revision only to an authorized caller. The pinned owner design declares `src/concurrency/optimistic_concurrency.rs` at line 2965.

# Does not own

This file does not own platform authentication, access grants, physical stock, settlement, journal posting or an external service’s committed outcome. Projects may link verified owner evidence but must not create a substitute receipt.

# Invariants

Apply this local rule: Recompare expected revision at commit; stale writes return the current revision only to an authorized caller. The boundary must also enforce durable comparison under contention. Preserve the existing project layout and wire behavior; route qualifying behavior through a separate versioned contract rather than reinterpreting legacy status.

# Integration

~~~text
Projects application and parallel workers
   ↓
Optimistic concurrency
   ↓
authoritative commit port
~~~

# Scalability

No semantic limit is imposed on compatible Projects records for this boundary. Bound a single request by admitted work, snapshot and byte budget; persist resumable batch progress and return backpressure instead of dropping accepted work.

# Determinism

Replaying identical typed input at the same authority and source revisions must preserve outcome and identity. Record aggregate_id, expected_revision, operation_id; use injected time and stable scoped ordering rather than task completion order.

# Resource safety

Use safe Rust with scoped resource leases and bounded reads. Do not hold a transaction across network calls; preserve the original operation on interruption.

# Errors

Use stable typed outcomes: RevisionConflict / Busy. Classify an uncertain write separately from proven no-effect; diagnostics must avoid private payloads.

# Serialization

Carry explicit schema version and aggregate_id, expected_revision, operation_id. Keep optional, missing and invalid inputs distinct; reject unmapped state-changing versions without mutation.

# Testing

**Proposed; NotRun.** NotRun. Two commands start from the same baseline revision and attempt incompatible changes. At most one advances the active pointer; the loser receives conflict and both original proposals remain traceable. For optimistic concurrency, run the following synthetic assertion without contacting real owners or providers: Give two revisions identical totals but different qualified source rows. Replay the original cut without mixing rows from the newer cut.
