<!-- Delegated stage decision scope; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify delegation for correct review action and approved revision.

# Does not own

This file does not own creating grants or executing decisions.

# Invariants

Consulted role isn't delegation to approve, and delegated rev2 doesn't apply to rev3.

# Integration

~~~text
Original currrent authority receipt and stage intent
   ↓
Delegated stage decision scope
   ↓
Decision guard
~~~

# Scalability

Lookup live delegation scoped by stage.

# Determinism

Check expiry and exact payload revision.

# Resource safety

Do not reveal hidden delegate refs on denial.

# Errors

DelegationUnverified, ScopeMismatch.

# Serialization

Keep private owner receipt and allowed effect type.

# Testing

**Proposed; NotRun.** Attempt approval using acknowledgment permission and fail closed.
