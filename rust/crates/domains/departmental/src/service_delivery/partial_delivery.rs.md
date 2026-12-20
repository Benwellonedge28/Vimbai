<!-- Exact partial delivery status; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve 7 delivered as separate to remaining 3.

# Does not own

This file does not own cancelling undelivered service.

# Invariants

Requested 10 minus delivered7 yields 3 undelivered, distinct from 4 unaccepted.

# Integration

~~~text
Original request and qualified partial delivery refs
   ↓
Exact partial delivery status
   ↓
Progress tracking
~~~

# Scalability

Track slices by original delivery IDs.

# Determinism

Use exact comparable quantities.

# Resource safety

No automatic acceptance or cancellation.

# Errors

PartialDelivery, ScopeMismatch.

# Serialization

Store request, delivered and remainder.

# Testing

**Proposed; NotRun.** Same receipt replay never changes remainder.
