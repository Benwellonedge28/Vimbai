<!-- Reservation replay identity; planned design only, no implementation claimed. -->

# Ownership

This file owns stable scoped hold identity and outcome reference.

# Does not own

This file does not own allocating twice or certifying bank movement.

# Invariants

After lost reply recover original reservation evidence; same ID different revision or amount conflicts.

# Integration

~~~text
Authorized budget reservation request
   ↓
Reservation replay identity
   ↓
Reservation store and caller
~~~

# Scalability

Use scoped unique lookup and bounded resolution reads.

# Determinism

Bind original request fingerprint to trace ID.

# Resource safety

Admission and consumption share authority; no speculative second hold.

# Errors

CapacityExceeded, ReplayConflict.

# Serialization

Encode Book, opaque reservation ID and request binding version.

# Testing

**Proposed; NotRun.** Concurrent USD60 holds on USD100 cannot both succeed; lost ACK replays one original receipt.
