<!-- Scope criteria immutable binding; planned design only, no implementation claimed. -->

# Ownership

This file owns bind approval criteria to exact scope edition.

# Does not own

This file does not own approval of a successor by default.

# Invariants

Criteria approved with scope A do not apply to pending or competing B.

# Integration

~~~text
Original approval and candidate scope
   ↓
Scope criteria immutable binding
   ↓
Change requaliﬁcation
~~~

# Scalability

Page criteria IDs by scope edition.

# Determinism

Freeze revision digest for comparison.

# Resource safety

Block stale basis before mutation.

# Errors

CriteriaRevisionMismatch.

# Serialization

Retain initial criteria alongside pending amendments.

# Testing

**Proposed; NotRun.** Competing baseline wins; A retains its criteria and B cannot reuse.
