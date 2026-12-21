<!-- Approval policy binding; planned design only, no implementation claimed. -->

# Ownership

This file owns effective approval policy reference.

# Does not own

This file does not own decision issuance or access grants.

# Invariants

Approval binds intended action and exact governed revision.

# Integration

~~~text
Approval policy registry
   ↓
Approval policy binding
   ↓
Work release qualification
~~~

# Scalability

Cache by immutable policy revision.

# Determinism

Stable effective cut selects policy revision.

# Resource safety

Missing approval authority blocks transition.

# Errors

StaleApproval, MissingApprovalPolicy.

# Serialization

Store policy revision and exact approval proof reference.

# Testing

**Proposed; NotRun.** Change scope after V1 decision and reject old approval.
