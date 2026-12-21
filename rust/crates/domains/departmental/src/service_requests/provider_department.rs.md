<!-- Authorized provider and beneficiary identities; planned design only, no implementation claimed. -->

# Ownership

This file owns validate service-request parties against versioned scope.

# Does not own

This file does not own reshaping department ownership.

# Invariants

Equal quantity supplied by wrong beneficiary does not qualify.

# Integration

~~~text
Stable provider/beneficiary refs and request Q rev3
   ↓
Authorized provider and beneficiary identities
   ↓
Service authorization check
~~~

# Scalability

Index only permitted department refs.

# Determinism

Pin party identity, role and revision.

# Resource safety

Prevent discovery of alternate department.

# Errors

PartyScopeMismatch.

# Serialization

Retain opaque party IDs and allowed evidence.

# Testing

**Proposed; NotRun.** Swap beneficiary with equal 7 delivered and deny qualification.
