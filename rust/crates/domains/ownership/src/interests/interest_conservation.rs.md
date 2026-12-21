<!-- Conserve assigned and unassigned interests; planned design only, no implementation claimed. -->

# Ownership

This file owns same-basis sum and exact residue for pooled positions.

# Does not own

This file does not own custody attestations or reassignment authority.

# Invariants

Unassigned residue remains separate; no automatic even division

# Integration

~~~text
Qualified custodial position and ownership edges
   ↓
Conserve assigned and unassigned interests
   ↓
Register allocation review
~~~

# Scalability

Validate bounded batches against stable position revision

# Determinism

Exact amounts and sorted allocation keys

# Resource safety

Wrong Book interest cannot reduce residue

# Errors

InterestOverAllocation

# Serialization

PoolId, unit basis, total, assigned and retained residual

# Testing

**Proposed; NotRun.** Pool60 with interests25 and20 retains15 unassigned.
