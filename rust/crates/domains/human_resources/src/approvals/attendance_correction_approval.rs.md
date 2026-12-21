<!-- Correction approval immutability; planned design only, no implementation claimed. -->

# Ownership

This file owns verify accepted approval on linked correction.

# Does not own

This file does not own rewriting attendance or finance.

# Invariants

Lost reply returns same keyed approval; revoked offline grants never authorize untouched queued request.

# Integration

~~~text
Original correction and qualified approval receipt
   ↓
Correction approval immutability
   ↓
Attendance owner gate
~~~

# Scalability

Index scoped approval intent records.

# Determinism

Pin digest, expected revision and live role.

# Resource safety

No new approval while unknown.

# Errors

RevokedGrant, OutcomeUnknown.

# Serialization

Retain original and updated approval separately.

# Testing

**Proposed; NotRun.** Retry after lost result; no second approval or time delta.
