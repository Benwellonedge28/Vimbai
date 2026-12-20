<!-- Subscription revocation trace; planned design only, no implementation claimed. -->

# Ownership

This file owns record private authorization lifecycle reference.

# Does not own

This file does not own broadcasting notice or exposing subscriber history.

# Invariants

Once revoked buffered events cannot reveal payload or even existence.

# Integration

~~~text
Current authority revocation and scoped subscription identity
   ↓
Subscription revocation trace
   ↓
Read gate audit
~~~

# Scalability

Page internal revoke events by authorized scope.

# Determinism

Check effective time under authority owner record.

# Resource safety

No information about buffered events in denial.

# Errors

ScopeRevoked.

# Serialization

Retain private decision ref without event content.

# Testing

**Proposed; NotRun.** Next read after revocation returns no protected payload or count.
