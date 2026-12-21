<!-- Duplicate detection; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `synchronisation::duplicate_detection` boundary under Projects. Same scoped ID and same canonical request returns original status; changed request is a typed conflict. The pinned owner design declares `src/synchronisation/duplicate_detection.rs` at line 2915.

# Does not own

This file does not own platform authentication, access grants, physical stock, settlement, journal posting or an external service’s committed outcome. Projects may link verified owner evidence but must not create a substitute receipt.

# Invariants

Use original scoped operation identity; equal body and equal amount are insufficient for duplicate qualification. Apply this local rule: Same scoped ID and same canonical request returns original status; changed request is a typed conflict. The boundary must also enforce retain original operation identity until authoritative terminal outcome. Preserve the existing project layout and wire behavior; route qualifying behavior through a separate versioned contract rather than reinterpreting legacy status.

# Integration

~~~text
Projects offline manifest or authorized federation peer
   ↓
Duplicate detection
   ↓
Projects command owner or reconciliation client
~~~

# Scalability

No semantic limit is imposed on compatible Projects records for this boundary. Bound a single request by admitted work, snapshot and byte budget; persist resumable batch progress and return backpressure instead of dropping accepted work.

# Determinism

Replaying identical typed input at the same authority and source revisions must preserve outcome and identity. Record operation_id, expected_revision, dependency_ids, authority_ref; use injected time and stable scoped ordering rather than task completion order.

# Resource safety

Use safe Rust with scoped resource leases and bounded reads. Do not hold a transaction across network calls; preserve the original operation on interruption.

# Errors

Use stable typed outcomes: Conflict / OutcomeUnknown. Classify an uncertain write separately from proven no-effect; diagnostics must avoid private payloads.

# Serialization

Carry explicit schema version and operation_id, expected_revision, dependency_ids, authority_ref. Keep optional, missing and invalid inputs distinct; reject unmapped state-changing versions without mutation.

# Testing

**Proposed; NotRun.** Archived integration scenario: NotRun. Save local progress under revision A, receive a transport acknowledgement, then learn the grant was revoked before application. Keep the draft for authorized recovery and leave authoritative progress unchanged. Isolated module check: Replay original operation A and also introduce distinct operation B with identical display fields. A counted once and B remains a separate pending record.
