<!-- Original assignment correction recovery; planned design only, no implementation claimed. -->

# Ownership

This file owns read back same scoped interrupted owner mutation.

# Does not own

This file does not own duplicating reassignment or restarting effects automatically.

# Invariants

After committed correction lost reply, resolve one original outcome; revoked offline change remains provisional.

# Integration

~~~text
Original operation ID/digest and current valid actor proof
   ↓
Original assignment correction recovery
   ↓
Assignment recovery
~~~

# Scalability

Resolve outstanding originals in bounded batches.

# Determinism

Pin original semantic request and authoritative epoch.

# Resource safety

Never new mutation from uncertainty.

# Errors

OutcomeUnknown, ActorRevoked.

# Serialization

Keep accepted proof and local pending status separately.

# Testing

**Proposed; NotRun.** Lost reply exact retry doesn't duplicate edit.
