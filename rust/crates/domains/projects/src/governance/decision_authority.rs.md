<!-- Qualified stage authority; planned design only, no implementation claimed. -->

# Ownership

This file owns validate actor's allowed decision kind and revision.

# Does not own

This file does not own granting roles or making decisions.

# Invariants

Consulted participant cannot approve from acknowledgment permission.

# Integration

~~~text
Scoped authority and candidate decision
   ↓
Qualified stage authority
   ↓
Stage review gate
~~~

# Scalability

Resolve decision rights per scoped actor.

# Determinism

Pin approved authority and current decision scope.

# Resource safety

No escalation based on role description.

# Errors

DecisionNotAuthorized.

# Serialization

Store typed allowed actions and private authority ref.

# Testing

**Proposed; NotRun.** Consulted acknowledgement fails approval qualification.
