<!-- Decision register role separation; planned design only, no implementation claimed. -->

# Ownership

This file owns record original decision history and referenced edition.

# Does not own

This file does not own changing scope or applying approvals.

# Invariants

Acknowledgment for rev2 and later qualified approval are distinct immutable records; neither applies to rev3.

# Integration

~~~text
Accepted governance decision records
   ↓
Decision register role separation
   ↓
Project oversight
~~~

# Scalability

Page by stage and exact scope.

# Determinism

Pin revision when decision made.

# Resource safety

Do not overwrite with latest decision role.

# Errors

DecisionScopeMismatch.

# Serialization

Store actor role, edition and proof separately.

# Testing

**Proposed; NotRun.** Read rev2 history, rev3 not approved.
