<!-- Projects failure classification contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `resilience::failure_classification` boundary under Projects. Separate permanent rejection, definitive no-write, temporarily unavailable and unknown outcomes.

# Does not own

This file does not own platform authentication, access grants, physical stock, settlement, journal posting or an external service’s committed outcome. Projects may link verified owner evidence but must not create a substitute receipt; no actions or permissions are applied by this read model; no external dispatch, physical control, or financial effect.

# Invariants

Apply this local rule: Separate permanent rejection, definitive no-write, temporarily unavailable and unknown outcomes. The boundary must also enforce distinguish proven no-effect from unknown outcome. Preserve the existing project layout and wire behavior; route qualifying behavior through a separate versioned contract rather than reinterpreting legacy status.

# Integration

~~~text
interrupted Projects workflow
   ↓
Projects failure classification contract
   ↓
retry or recovery coordinator
~~~

# Scalability

No semantic limit is imposed on compatible Projects records for this boundary. Bound a single request by admitted work, snapshot and byte budget; persist resumable batch progress and return backpressure instead of dropping accepted work.

# Determinism

Replaying identical typed input at the same authority and source revisions must preserve outcome and identity. Record operation_id, stage, owner, outcome_ref; use injected time and stable scoped ordering rather than task completion order.

# Resource safety

Use safe Rust with scoped resource leases and bounded reads. Do not hold a transaction across network calls; preserve the original operation on interruption.

# Errors

Use stable typed outcomes: DependencyUnavailable / OutcomeUnknown. Classify an uncertain write separately from proven no-effect; diagnostics must avoid private payloads.

# Serialization

Carry explicit schema version and operation_id, stage, owner, outcome_ref. Keep optional, missing and invalid inputs distinct; reject unmapped state-changing versions without mutation.

# Testing

**Proposed; NotRun.** Restore a valid snapshot whose active pointer names the wrong approved edition. Writes stay blocked. After a verified repair, reconcile the original uncertain operation to its authoritative receipt without another effect. Verify the failure classification result tracks its own scoped evidence; an unavailable owner result stays unresolved.
