<!-- Local owner readiness gate; planned design only, no implementation claimed. -->

# Ownership

This file owns projecting startup readiness from actual local owner stores.

# Does not own

This file does not own activating recovered data or creating empty replacement Books.

# Invariants

A restored directory is not a ready owner store. Preserve existing staged data and report unavailable when the owner port is not ready.

# Integration

~~~text
Startup binding and owner store health
   ↓
Local owner readiness gate
   ↓
Local startup status
~~~

# Scalability

Evaluate statuses by service without global work queues.

# Determinism

Pin startup attempt and observed store version.

# Resource safety

Use read-only observations before declaring readiness.

# Errors

Staged, StoreUnavailable and Ready are distinct.

# Serialization

Persist boot attempt and required owner readiness evidence.

# Testing

**Proposed; NotRun.** Open restored path with unavailable store; no empty replacement Book is created.
