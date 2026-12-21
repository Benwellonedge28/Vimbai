<!-- Projects baseline repository contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `persistence::baseline_repository` boundary under Projects. Insert immutable baseline edition and atomically compare-and-set only its active pointer.

# Does not own

This file does not own platform authentication, access grants, physical stock, settlement, journal posting or an external service’s committed outcome. Projects may link verified owner evidence but must not create a substitute receipt; no actions or permissions are applied by this read model; no external dispatch, physical control, or financial effect.

# Invariants

Apply this local rule: Insert immutable baseline edition and atomically compare-and-set only its active pointer. The boundary must also enforce decisive compare-and-set and commit visibility. Preserve the existing project layout and wire behavior; route qualifying behavior through a separate versioned contract rather than reinterpreting legacy status.

# Integration

~~~text
validated Projects command
   ↓
Projects baseline repository contract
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

**Proposed; NotRun.** Interrupt after commit, before reply. Resolve by original scoped operation ID: one project revision, one outbox occurrence and the same durable receipt. Interrupt before the transaction commits: none of the three exists. Verify the baseline repository result tracks its own scoped evidence; an unavailable owner result stays unresolved.
