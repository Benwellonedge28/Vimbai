<!-- Sales contract: quantity snapshot; planned design only, no implementation claimed. -->

# Ownership

This file owns Freeze scoped line quantity basis.

# Does not own

This file does not own Inventory reservation.

# Invariants

Amending four to five produces a different approval input

# Integration

~~~text
Order candidate and Common quantities
   ↓
Sales contract: quantity snapshot
   ↓
Approval binding
~~~

# Scalability

Update explicitly changed lines only

# Determinism

Canonical units and stable line IDs

# Resource safety

Reject unit mismatch before commit

# Errors

Stale proof versus malformed quantity

# Serialization

Exact quantity and unit per revision

# Testing

**Proposed; NotRun.** Four-unit approval cannot authorize five-unit successor
