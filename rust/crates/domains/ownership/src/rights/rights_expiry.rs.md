<!-- Distinguish current expiry from historic qualification; planned design only, no implementation claimed. -->

# Ownership

This file owns expiry evaluation at named record-date cut.

# Does not own

This file does not own retroactive cancellation.

# Invariants

Check scoped effective interval against requested cut, not server clock

# Integration

~~~text
Right terms owner
   ↓
Distinguish current expiry from historic qualification
   ↓
Exercise capability review
~~~

# Scalability

Use indexed interval bounds and cursor by RightId

# Determinism

Explicit time zone and boundary notation

# Resource safety

Do not mutate historical exercise or issue state

# Errors

RightExpired only for new operation beyond limit

# Serialization

RightId, effective interval, record-date revision and status

# Testing

**Proposed; NotRun.** Revoked or stale grant blocks new action while old qualified outcome remains visible.
