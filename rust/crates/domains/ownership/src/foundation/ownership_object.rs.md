<!-- Scope objects independently of labels; planned design only, no implementation claimed. -->

# Ownership

This file owns typed object selector within issuer and class.

# Does not own

This file does not own asset mutation or Book role.

# Invariants

Object identity is issuer plus object namespace, never class label alone

# Integration

~~~text
Asset or instrument owner
   ↓
Scope objects independently of labels
   ↓
Ownership intake
~~~

# Scalability

Index issuer and object class

# Determinism

Compare canonical scope and stable ID

# Resource safety

Reject cross-issuer substitution without mutating ownership

# Errors

ObjectScopeMismatch

# Serialization

IssuerId, ObjectId and class revision

# Testing

**Proposed; NotRun.** Two class labels shared by unrelated issuers do not coalesce.
