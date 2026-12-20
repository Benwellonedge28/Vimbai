<!-- Require current independent observation coverage; planned design only, no implementation claimed. -->

# Ownership

This file owns Immediate cash readiness view.

# Does not own

This file does not own Authorizing movement.

# Invariants

Unverified institution balance keeps scope partial.

# Integration

~~~text
Scoped available evidence
   ↓
Require current independent observation coverage
   ↓
Treasury overview
~~~

# Scalability

Page all eligible accounts.

# Determinism

Pin snapshot.

# Resource safety

No complete marker on gaps.

# Errors

CoverageIncomplete.

# Serialization

Coverage and account receipts.

# Testing

**Proposed; NotRun.** One unverified balance cannot enter qualified available.
