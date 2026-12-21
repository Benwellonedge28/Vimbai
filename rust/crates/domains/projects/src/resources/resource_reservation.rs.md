<!-- Guard intersecting resource holds; planned design only, no implementation claimed. -->

# Ownership

This file owns admit exact scoped reservation against owner capacity version.

# Does not own

This file does not own operating resources.

# Invariants

Against eight hours, two six-hour claims cannot both reserve.

# Integration

~~~text
Scoped resource owner proof and requests
   ↓
Guard intersecting resource holds
   ↓
Reservation owner
~~~

# Scalability

Serialize intersecting resource windows only.

# Determinism

Atomic compare-and-swap against exact capacity cut.

# Resource safety

No clipping or reissuing under uncertainty.

# Errors

InsufficientCapacity, StaleRevision.

# Serialization

Persist attempted and admitted reservations separately.

# Testing

**Proposed; NotRun.** Race claims and verify at most one six-hour hold.
