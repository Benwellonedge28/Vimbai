<!-- Interrupted Change; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `resilience::interrupted_change` boundary under Projects. Reconcile approval and application separately; never infer completion from approval. The planned target `src/resilience/interrupted_change.rs` is declared in its pinned owner design, line 3009.

# Does not own

This file does not own platform authentication, access grants, physical stock, settlement, journal posting or an external service’s committed outcome. Projects may link verified owner evidence but must not create a substitute receipt.

# Invariants

Apply this local rule: Reconcile approval and application separately; never infer completion from approval. The boundary must also enforce distinguish proven no-effect from unknown outcome. Preserve the existing project layout and wire behavior; route qualifying behavior through a separate versioned contract rather than reinterpreting legacy status.

# Integration

~~~text
interrupted Projects workflow
   ↓
Interrupted Change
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

**Proposed; NotRun.** Original suite case: Restore a valid snapshot whose active pointer names the wrong approved edition. Writes stay blocked. After a verified repair, reconcile the original uncertain operation to its authoritative receipt without another effect. Isolate this module with one fixture that satisfies its rule and one changing only the governed fact. Require this module-specific result: Reconcile approval and application separately; never infer completion from approval.
