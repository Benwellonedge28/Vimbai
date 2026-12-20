<!-- Original baseline reconstruction; planned design only, no implementation claimed. -->

# Ownership

This file owns reconstruct historical scope under immutable edition.

# Does not own

This file does not own re-approving plan or rewriting history.

# Invariants

Historical baseline A remains readable after other approval wins race.

# Integration

~~~text
Archived baseline and activation history
   ↓
Original baseline reconstruction
   ↓
As-of project projection
~~~

# Scalability

Page historical partitions.

# Determinism

Read fixed cut and edition.

# Resource safety

No latest fallback on missing snapshot.

# Errors

HistoricalEditionMissing.

# Serialization

Retain as-of cut and original edition.

# Testing

**Proposed; NotRun.** Promote new edition then reproduce original A.
