<!-- Catalogue membership update; planned design only, no implementation claimed. -->

# Ownership

This file owns Expected-version member additions and removals.

# Does not own

This file does not own Stock mutation, billing or posting.

# Invariants

Apply same authorized edition once and never use cache grant as authority

# Integration

~~~text
Qualified catalogue revision and current access evidence
   ↓
Catalogue membership update
   ↓
Catalogue membership projection
~~~

# Scalability

Limit transaction footprint by configured budget

# Determinism

Canonical delta order and original operation ID

# Resource safety

Validate all changes before commit

# Errors

Conflicting duplicate, stale and revoked distinct

# Serialization

Scope, expected revision and member deltas

# Testing

**Proposed; NotRun.** Replay publication then revoke; no second membership effect
