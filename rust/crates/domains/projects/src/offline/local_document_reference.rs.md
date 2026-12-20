<!-- Projects local document reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `offline::local_document_reference` boundary under Projects. Store scoped reference and availability separately; absent bytes do not make an empty document.

# Does not own

This file does not own platform authentication, access grants, physical stock, settlement, journal posting or an external service’s committed outcome. Projects may link verified owner evidence but must not create a substitute receipt; no actions or permissions are applied by this read model; no external dispatch, physical control, or financial effect.

# Invariants

Apply this local rule: Store scoped reference and availability separately; absent bytes do not make an empty document. The boundary must also enforce provisional local evidence only. Preserve the existing project layout and wire behavior; route qualifying behavior through a separate versioned contract rather than reinterpreting legacy status.

# Integration

~~~text
authorized local workspace
   ↓
Projects local document reference contract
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

**Proposed; NotRun.** Save local progress under revision A, receive a transport acknowledgement, then learn the grant was revoked before application. Keep the draft for authorized recovery and leave authoritative progress unchanged. Verify the local document reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.
