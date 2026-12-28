<!-- Observed clearing status; planned design only, no implementation claimed. -->

# Ownership

This file owns retention of the provider’s clearing observation.

# Does not own

This file does not own settlement confirmation, allocation or posting.

# Invariants

Cleared is a feed observation, not proof of settled, applied or posted status.

# Integration

~~~text
Scoped provider event
   ↓
Observed clearing status
   ↓
Settlement review
~~~

# Scalability

Page by account and period.

# Determinism

Pin event revision and original label.

# Resource safety

Do not invoke any financial action.

# Errors

UnknownLabel and ObservationConflict are not settled.

# Serialization

Record original status and normalized evidence state independently.

# Testing

**Proposed; NotRun.** USD100 labeled cleared without settlement proof stays observation only.
