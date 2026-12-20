<!-- Read supplier status; planned design only, no implementation claimed. -->

# Ownership

This file owns Expose qualified supplier status and version separately from indicators.

# Does not own

This file does not own Suspension or award action from scores.

# Invariants

Risk flag alone cannot change supplier eligibility

# Integration

~~~text
Supplier status owner and performance observations
   ↓
Read supplier status
   ↓
Sourcing review
~~~

# Scalability

Read only needed status and evidence

# Determinism

Same cut yields same published state

# Resource safety

Mask unrelated supplier evidence

# Errors

Missing status is unknown not approved

# Serialization

Scoped status revision, observational flags

# Testing

**Proposed; NotRun.** Risk indicator alone does not mark suspended
