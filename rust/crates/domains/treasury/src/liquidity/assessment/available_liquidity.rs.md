<!-- Qualify availability without pooling restrictions; planned design only, no implementation claimed. -->

# Ownership

This file owns Native available projection.

# Does not own

This file does not own Funding movements.

# Invariants

Restricted and expected remain distinct; never rely on internal completion as cash proof.

# Integration

~~~text
Authorized cash basis
   ↓
Qualify availability without pooling restrictions
   ↓
Treasury views
~~~

# Scalability

Page account cohorts.

# Determinism

Pin metric and cut.

# Resource safety

No implicit FX.

# Errors

AvailabilityUnqualified.

# Serialization

Available restricted and forecast rows.

# Testing

**Proposed; NotRun.** USD100 available, EUR100 restricted and expected USD50 stay separate.
