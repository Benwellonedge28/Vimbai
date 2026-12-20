<!-- Assignment interval history; planned design only, no implementation claimed. -->

# Ownership

This file owns project effective dated assignment revisions.

# Does not own

This file does not own revising historical appointment or pay.

# Invariants

Reassignment starts a new interval; earlier department and job records remain reconstructible.

# Integration

~~~text
Qualified assignment revision and effective boundaries
   ↓
Assignment interval history
   ↓
Workforce historical view
~~~

# Scalability

Page history at frozen as-of cut.

# Determinism

Pin effective and recorded times.

# Resource safety

Never overwrite prior valid interval.

# Errors

HistoricalCoverageUnknown and IntervalConflict.

# Serialization

Carry prior/successor scoped revisions and interval.

# Testing

**Proposed; NotRun.** As-of before reassignment displays original assignment.
