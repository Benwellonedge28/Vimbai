<!-- Explicit planning remainder; planned design only, no implementation claimed. -->

# Ownership

This file owns compute uncovered planning quantity.

# Does not own

This file does not own reserving actual carrier capacity.

# Invariants

Request 12 with qualified capacity 10 yields shortage two, not twelve committed.

# Integration

~~~text
Scoped demand and capacity owner snapshot
   ↓
Explicit planning remainder
   ↓
Planning review
~~~

# Scalability

Stream capacity partitions without silent clipping.

# Determinism

Freeze availability revision and units.

# Resource safety

No live instructions or holds from shortage report.

# Errors

UnknownAvailability and Shortage distinct.

# Serialization

Retain request, qualified capacity, exact residual and scope.

# Testing

**Proposed; NotRun.** 12/10 yields two unallocated; missing availability stays unresolved.
