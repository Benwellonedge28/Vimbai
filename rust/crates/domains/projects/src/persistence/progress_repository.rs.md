<!-- Progress Repository; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `persistence::progress_repository` boundary under Projects. Append observed quantity and accepted quantity as separate facts with evidence and unit references. The planned target `src/persistence/progress_repository.rs` is declared in its pinned owner design, line 2738.

# Does not own

This file does not own platform authentication, access grants, physical stock, settlement, journal posting or an external service’s committed outcome. Projects may link verified owner evidence but must not create a substitute receipt.

# Invariants

Apply this local rule: Append observed quantity and accepted quantity as separate facts with evidence and unit references. The boundary must also enforce decisive compare-and-set and commit visibility. Preserve the existing project layout and wire behavior; route qualifying behavior through a separate versioned contract rather than reinterpreting legacy status.

# Integration

~~~text
validated Projects command
   ↓
Progress Repository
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

**Proposed; NotRun.** Original suite case: Interrupt after commit, before reply. Resolve by original scoped operation ID: one project revision, one outbox occurrence and the same durable receipt. Interrupt before the transaction commits: none of the three exists. Isolate this module with one fixture that satisfies its rule and one changing only the governed fact. Require this module-specific result: Append observed quantity and accepted quantity as separate facts with evidence and unit references.
