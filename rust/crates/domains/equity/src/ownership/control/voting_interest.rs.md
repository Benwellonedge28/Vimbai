<!-- Keep voting qualification independent; planned design only, no implementation claimed. -->

# Ownership

This file owns voting calculation reference from applicable class terms.

# Does not own

This file does not own control decision or Book access.

# Invariants

Pending holder registration or proposed evidence grants neither confirmed votes nor Book access

# Integration

~~~text
Qualified holder and class terms
   ↓
Keep voting qualification independent
   ↓
Governance review
~~~

# Scalability

Aggregate by eligible class and recorded cut

# Determinism

Freeze terms revision and exact eligible basis

# Resource safety

No direct Access Control writes

# Errors

VotingQualificationMissing

# Serialization

InterestId, terms revision, eligible units and proof

# Testing

**Proposed; NotRun.** Draft holder change adds zero confirmed votes and no grants.
