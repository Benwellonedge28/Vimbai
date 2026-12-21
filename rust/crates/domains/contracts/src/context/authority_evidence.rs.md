<!-- Authority and scope binding; planned design only, no implementation claimed. -->

# Ownership

This file owns current evidence of actor authority within contract scope.

# Does not own

This file does not own authorizing other Books or creating permissions.

# Invariants

Actor identity alone never qualifies; require scope, policy revision, effective cut and action

# Integration

~~~text
Security and Access Control owner decisions
   ↓
Authority and scope binding
   ↓
Contracts command gate
~~~

# Scalability

lookup narrow binding before material reads

# Determinism

pin policy and original command binding

# Resource safety

denials reveal neither record metadata nor durable effects

# Errors

AuthorityExpired, WrongScope

# Serialization

minimum decision reference and typed denial

# Testing

**Proposed; NotRun.** Another Book or expired policy returns no metadata; later valid retry links to original binding.
