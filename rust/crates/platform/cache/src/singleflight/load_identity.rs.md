<!-- Equivalent refresh load identity; planned design only, no implementation claimed. -->

# Ownership

This file owns coalescing qualified misses by source, scope and generation.

# Does not own

This file does not own admission budgets or access decisions.

# Invariants

Only equivalent and authorized targets can join; cancelled waiter does not cancel another caller's eligible result.

# Integration

~~~text
Qualified misses
   ↓
Equivalent refresh load identity
   ↓
Refresh coordinator
~~~

# Scalability

Bound waiters and retain cancellation cleanup.

# Determinism

Stable scoped identities include generation and visibility constraints.

# Resource safety

Never share across audiences.

# Errors

IdentityMismatch and WaiterExhausted differ.

# Serialization

Store scope, target, generation and opaque identity.

# Testing

**Proposed; NotRun.** Two equivalent requests get one refresh; another generation or Book gets separate work.
