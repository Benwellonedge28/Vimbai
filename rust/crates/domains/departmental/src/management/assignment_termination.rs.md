<!-- End of authority at approved time; planned design only, no implementation claimed. -->

# Ownership

This file owns record official appointment expiry independently of cached status.

# Does not own

This file does not own mutating unrelated Book rights.

# Invariants

Ending at noon denies new 12:01 action even if cache still shows assignment.

# Integration

~~~text
Prior authorized appointment and term end proof
   ↓
End of authority at approved time
   ↓
Permission evidence projection
~~~

# Scalability

Page qualified terms under governing scope.

# Determinism

Use authoritative effective expiry and action cutoff.

# Resource safety

Cache cannot override live revoked state.

# Errors

AppointmentExpired.

# Serialization

Keep appoint/terminate refs and current decision separately.

# Testing

**Proposed; NotRun.** 12:01 request using pre-noon proof fails.
