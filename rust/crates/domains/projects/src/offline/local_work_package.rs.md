<!-- Local Work Package; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `offline::local_work_package` boundary under Projects. Maintain draft hierarchy and block publishing when a parent is missing or no longer eligible. The planned target `src/offline/local_work_package.rs` is declared in its pinned owner design, line 2869.

# Does not own

This file does not own platform authentication, access grants, physical stock, settlement, journal posting or an external service’s committed outcome. Projects may link verified owner evidence but must not create a substitute receipt.

# Invariants

Apply this local rule: Maintain draft hierarchy and block publishing when a parent is missing or no longer eligible. The boundary must also enforce provisional local evidence only. Preserve the existing project layout and wire behavior; route qualifying behavior through a separate versioned contract rather than reinterpreting legacy status.

# Integration

~~~text
authorized local workspace
   ↓
Local Work Package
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

**Proposed; NotRun.** Original suite case: Save local progress under revision A, receive a transport acknowledgement, then learn the grant was revoked before application. Keep the draft for authorized recovery and leave authoritative progress unchanged. Isolate this module with one fixture that satisfies its rule and one changing only the governed fact. Require this module-specific result: Maintain draft hierarchy and block publishing when a parent is missing or no longer eligible.
