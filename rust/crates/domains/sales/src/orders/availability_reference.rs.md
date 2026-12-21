<!-- Sales contract: availability reference; planned design only, no implementation claimed. -->

# Ownership

This file owns Link independently qualified availability evidence.

# Does not own

This file does not own Inventory stock and reservation.

# Invariants

One last available unit permits at most one admitted reservation

# Integration

~~~text
Inventory observation and scoped outcome
   ↓
Sales contract: availability reference
   ↓
Order projection
~~~

# Scalability

Query only scoped lines

# Determinism

Keep cut and quantity evidence

# Resource safety

A timeout never becomes a rejected reservation

# Errors

Unknown distinct from insufficient

# Serialization

Availability and reservation as separate fields

# Testing

**Proposed; NotRun.** Resolve winning reservation by original identity
