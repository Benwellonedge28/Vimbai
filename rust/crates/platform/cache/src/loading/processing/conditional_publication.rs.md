<!-- Generation-checked refill publication; planned design only, no implementation claimed. -->

# Ownership

This file owns the atomic publication gate for derived refills.

# Does not own

This file does not own source writes or invalidation policy.

# Invariants

Publish only when captured generation still matches current and source proof qualifies.

# Integration

~~~text
Refill candidate and active generation
   ↓
Generation-checked refill publication
   ↓
Derived cache writer
~~~

# Scalability

Coordinate per key and generation.

# Determinism

Pin source edition through atomic compare-and-publish.

# Resource safety

Never repopulate stale value after failure.

# Errors

GenerationChanged and QualificationExpired differ.

# Serialization

Store key scope, captured generation and qualified source ref.

# Testing

**Proposed; NotRun.** A generation 7 refill cannot publish into generation 8 even before old TTL expires.
