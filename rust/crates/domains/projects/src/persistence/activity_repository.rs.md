<!-- Activity repository; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `persistence::activity_repository` boundary under Projects. Store start/finish transitions with operation identity and never infer actual dates from planned ones. The pinned owner design declares `src/persistence/activity_repository.rs` at line 2734.

# Does not own

This file does not own platform authentication, access grants, physical stock, settlement, journal posting or an external service’s committed outcome. Projects may link verified owner evidence but must not create a substitute receipt.

# Invariants

Apply this local rule: Store start/finish transitions with operation identity and never infer actual dates from planned ones. The boundary must also enforce decisive compare-and-set and commit visibility. Preserve the existing project layout and wire behavior; route qualifying behavior through a separate versioned contract rather than reinterpreting legacy status.

# Integration

~~~text
validated Projects command
   ↓
Activity repository
   ↓
Projects persistence adapter and read side
~~~

# Scalability

No semantic limit is imposed on compatible Projects records for this boundary. Bound a single request by admitted work, snapshot and byte budget; persist resumable batch progress and return backpressure instead of dropping accepted work.

# Determinism

Replaying identical typed input at the same authority and source revisions must preserve outcome and identity. Record expected_revision, committed_revision, operation_id; use injected time and stable scoped ordering rather than task completion order.

# Resource safety

Use safe Rust with scoped resource leases and bounded reads. Do not hold a transaction across network calls; preserve the original operation on interruption.

# Errors

Use stable typed outcomes: RevisionConflict / OutcomeUnknown. Classify an uncertain write separately from proven no-effect; diagnostics must avoid private payloads.

# Serialization

Carry explicit schema version and expected_revision, committed_revision, operation_id. Keep optional, missing and invalid inputs distinct; reject unmapped state-changing versions without mutation.

# Testing

**Proposed; NotRun.** NotRun. Interrupt after commit, before reply. Resolve by original scoped operation ID: one project revision, one outbox occurrence and the same durable receipt. Interrupt before the transaction commits: none of the three exists. For activity repository, run the following synthetic assertion without contacting real owners or providers: Record an estimate and independently evidenced actual for the same scoped object. Equal numeric values must not elevate the estimate or double-count the qualified result.
