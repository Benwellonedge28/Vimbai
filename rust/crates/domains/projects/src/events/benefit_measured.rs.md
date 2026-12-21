<!-- Projects benefit measured contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `events::benefit_measured` boundary under Projects. Carry measurement methodology, period and baseline; avoid turning it into receipt evidence.

# Does not own

This file does not own platform authentication, access grants, physical stock, settlement, journal posting or an external service’s committed outcome. Projects may link verified owner evidence but must not create a substitute receipt; no external publication or dispatch, physical control, protected operation, or financial effect.

# Invariants

Apply this local rule: Carry measurement methodology, period and baseline; avoid turning it into receipt evidence. The boundary must also enforce one occurrence per committed transition. Preserve the existing project layout and wire behavior; route qualifying behavior through a separate versioned contract rather than reinterpreting legacy status.

# Integration

~~~text
committed Projects operation + outbox
   ↓
Projects benefit measured contract
   ↓
Events transport and idempotent consumer
~~~

# Scalability

No semantic limit is imposed on compatible Projects records for this boundary. Bound a single request by admitted work, snapshot and byte budget; persist resumable batch progress and return backpressure instead of dropping accepted work.

# Determinism

Replaying identical typed input at the same authority and source revisions must preserve outcome and identity. Record occurrence_id, source_revision, event_version; use injected time and stable scoped ordering rather than task completion order.

# Resource safety

Use safe Rust with scoped resource leases and bounded reads. Do not hold a transaction across network calls; preserve the original operation on interruption.

# Errors

Use stable typed outcomes: EventNotCommitted / UnsupportedVersion. Classify an uncertain write separately from proven no-effect; diagnostics must avoid private payloads.

# Serialization

Carry explicit schema version and occurrence_id, source_revision, event_version. Keep optional, missing and invalid inputs distinct; reject unmapped state-changing versions without mutation.

# Testing

**Proposed; NotRun.** Commit then publish; terminate the worker before the delivery checkpoint. Replay yields two attempts with one occurrence ID and one consumer effect; no publication for a rolled-back commit. Verify the benefit measured result tracks its own scoped evidence; an unavailable owner result stays unresolved.
