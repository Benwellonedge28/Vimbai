<!-- Schedule Recovery; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `recovery::schedule_recovery` boundary under Projects. Rebuild forecast with original graph/calendar versions and compare before publishing. The planned target `src/recovery/schedule_recovery.rs` is declared in its pinned owner design, line 3032.

# Does not own

This file does not own platform authentication, access grants, physical stock, settlement, journal posting or an external service’s committed outcome. Projects may link verified owner evidence but must not create a substitute receipt.

# Invariants

Apply this local rule: Rebuild forecast with original graph/calendar versions and compare before publishing. The boundary must also enforce side-effect-free comparison before activation. Preserve the existing project layout and wire behavior; route qualifying behavior through a separate versioned contract rather than reinterpreting legacy status.

# Integration

~~~text
authorized recovery request and authoritative history
   ↓
Schedule Recovery
   ↓
Projects activation gate
~~~

# Scalability

No semantic limit is imposed on compatible Projects records for this boundary. Bound a single request by admitted work, snapshot and byte budget; persist resumable batch progress and return backpressure instead of dropping accepted work.

# Determinism

Replaying identical typed input at the same authority and source revisions must preserve outcome and identity. Record source_cut, original_operation_id, validated_outcome; use injected time and stable scoped ordering rather than task completion order.

# Resource safety

Use safe Rust with scoped resource leases and bounded reads. Do not hold a transaction across network calls; preserve the original operation on interruption.

# Errors

Use stable typed outcomes: OutcomeUnknown / ReconciliationMismatch. Classify an uncertain write separately from proven no-effect; diagnostics must avoid private payloads.

# Serialization

Carry explicit schema version and source_cut, original_operation_id, validated_outcome. Keep optional, missing and invalid inputs distinct; reject unmapped state-changing versions without mutation.

# Testing

**Proposed; NotRun.** Original suite case: Restore a valid snapshot whose active pointer names the wrong approved edition. Writes stay blocked. After a verified repair, reconcile the original uncertain operation to its authoritative receipt without another effect. Isolate this module with one fixture that satisfies its rule and one changing only the governed fact. Require this module-specific result: Rebuild forecast with original graph/calendar versions and compare before publishing.
