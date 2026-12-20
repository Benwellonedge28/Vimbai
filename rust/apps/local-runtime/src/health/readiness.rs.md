<!-- Local job and owner readiness statuses; planned design only, no implementation claimed. -->

# Ownership

This file owns projecting local completion separately from an owner effect status.

# Does not own

This file does not own declaring a covered domain effect committed.

# Invariants

A local review completion does not establish domain application; independently measured readiness is separate from either outcome.

# Integration

~~~text
Runtime job and owner outcome evidence
   ↓
Local job and owner readiness statuses
   ↓
Local presentation
~~~

# Scalability

Read status by scoped job id and page history.

# Determinism

Bind observations to the original work and evidence revision.

# Resource safety

Avoid issuing retries or effects from status rendering.

# Errors

LocalDone with EffectUnknown is not terminal business success.

# Serialization

Serialize local status and owner outcome separately.

# Testing

**Proposed; NotRun.** Show local review complete while absent owner receipt keeps effect unknown and does not resend.
