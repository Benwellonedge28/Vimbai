<!-- Immutable workforce interval history; planned design only, no implementation claimed. -->

# Ownership

This file owns project past roles by correct Book and effective cut.

# Does not own

This file does not own rolling back newer assignments.

# Invariants

Old and new department/job histories remain distinct after accepted reassignment.

# Integration

~~~text
Versioned employment and role records
   ↓
Immutable workforce interval history
   ↓
Historical workforce view
~~~

# Scalability

Page by stable intervals.

# Determinism

Use effective plus recorded cut independently.

# Resource safety

Missing historic proof never substitutes current state.

# Errors

HistoryUnavailable.

# Serialization

Store role/department refs and interval.

# Testing

**Proposed; NotRun.** Query earlier interval after change and confirm original unchanged.
