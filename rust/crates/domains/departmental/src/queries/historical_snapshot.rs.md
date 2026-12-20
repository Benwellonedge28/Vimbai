<!-- Stable historical snapshot query; planned design only, no implementation claimed. -->

# Ownership

This file owns read preserved snapshot under current grant.

# Does not own

This file does not own activating restored writer.

# Invariants

Revocation blocks resumed pageable read without changing saved snapshot.

# Integration

~~~text
Snapshot cut and live read authorization
   ↓
Stable historical snapshot query
   ↓
Historical query API
~~~

# Scalability

Bound pages at stable ordering.

# Determinism

Pinned source cut, live scope independent.

# Resource safety

No partial denied disclosure.

# Errors

ScopeRevoked, SnapshotMissing.

# Serialization

Retain snapshot ID and resume token scoped to original cut.

# Testing

**Proposed; NotRun.** Resume after revocation yields no rows; snapshot unchanged.
