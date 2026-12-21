<!-- Approval requirements; planned design only, no implementation claimed. -->

# Ownership

This file owns Resolve required proof by action and terms.

# Does not own

This file does not own Grant management or budget reservation.

# Invariants

Reject approval bound to different quote or changed quantity

# Integration

~~~text
Versioned Sales policy and Workflow proof
   ↓
Approval requirements
   ↓
Order gate
~~~

# Scalability

Bound policy queries and cache revision data only

# Determinism

Pinned action and policy version determine required proof

# Resource safety

Never coerce absent approval to waived

# Errors

Unauthorized and decision indeterminate separate

# Serialization

Policy ID, revision and action scope

# Testing

**Proposed; NotRun.** Quantity changes four to five, old proof blocks then valid new proof applies once
