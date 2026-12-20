<!-- Guard identity scope promotions; planned design only, no implementation claimed. -->

# Ownership

This file owns reject ambiguous employment scope linkage.

# Does not own

This file does not own registering or granting privileges.

# Invariants

Two Books with indistinguishable display names require independent IDs and authorization.

# Integration

~~~text
Scoped identity refs and destination qualifier
   ↓
Guard identity scope promotions
   ↓
Employment write guard
~~~

# Scalability

Validate claims within one partition.

# Determinism

Check stable subject plus Book before metadata.

# Resource safety

Block alternate Book details on conflict.

# Errors

ScopeMismatch, IdentityAmbiguous.

# Serialization

Keep identity scope proof and typed decision.

# Testing

**Proposed; NotRun.** Cross-Book lookup disallowed with no role effects.
