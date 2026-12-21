<!-- Offline capabilities; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `offline::offline_capabilities` boundary under Projects. Return an explicit allow/defer/deny matrix by operation and freshness. The pinned owner design declares `src/offline/offline_capabilities.rs` at line 2867.

# Does not own

This file does not own platform authentication, access grants, physical stock, settlement, journal posting or an external service’s committed outcome. Projects may link verified owner evidence but must not create a substitute receipt.

# Invariants

Offline capability projection is a supported local observation envelope, not proof an owner command completed externally. Apply this local rule: Return an explicit allow/defer/deny matrix by operation and freshness. The boundary must also enforce provisional local evidence only. Preserve the existing project layout and wire behavior; route qualifying behavior through a separate versioned contract rather than reinterpreting legacy status.

# Integration

~~~text
authorized local workspace
   ↓
Offline capabilities
   ↓
Projects reconnect queue
~~~

# Scalability

No semantic limit is imposed on compatible Projects records for this boundary. Bound a single request by admitted work, snapshot and byte budget; persist resumable batch progress and return backpressure instead of dropping accepted work.

# Determinism

Replaying identical typed input at the same authority and source revisions must preserve outcome and identity. Record device_operation_id, local_revision, source_revision; use injected time and stable scoped ordering rather than task completion order.

# Resource safety

Use safe Rust with scoped resource leases and bounded reads. Do not hold a transaction across network calls; preserve the original operation on interruption.

# Errors

Use stable typed outcomes: FreshnessUnknown / Deferred. Classify an uncertain write separately from proven no-effect; diagnostics must avoid private payloads.

# Serialization

Carry explicit schema version and device_operation_id, local_revision, source_revision. Keep optional, missing and invalid inputs distinct; reject unmapped state-changing versions without mutation.

# Testing

**Proposed; NotRun.** Archived integration scenario: NotRun. Save local progress under revision A, receive a transport acknowledgement, then learn the grant was revoked before application. Keep the draft for authorized recovery and leave authoritative progress unchanged. Isolated module check: Report local planning read capability plus unavailable original owner apply status. Verify cached read does not imply an applied plan.
