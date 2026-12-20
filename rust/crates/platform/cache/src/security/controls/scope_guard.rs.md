<!-- Scope check before cache access; planned design only, no implementation claimed. -->

# Ownership

This file owns enforcing stable namespace and current authority before cache inspection.

# Does not own

This file does not own grant issuance or changing source data.

# Invariants

TTL does not authorize disclosure; denied reads cannot distinguish a hit from absence.

# Integration

~~~text
Scoped lookup and authority
   ↓
Scope check before cache access
   ↓
Cache lookup
~~~

# Scalability

Index composite scope keys.

# Determinism

Identical key across Books is distinct.

# Resource safety

Deny before reading protected metadata.

# Errors

AccessDenied and ScopeMismatch are internal reasons.

# Serialization

Store minimal outcome with scoped reference.

# Testing

**Proposed; NotRun.** Two Books with the same key stay isolated; revoked reader sees no hit hints.
