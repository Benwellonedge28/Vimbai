<!-- Exact earliest finish; planned design only, no implementation claimed. -->

# Ownership

This file owns derive earliest finish from pinned scheduling basis.

# Does not own

This file does not own altering duration or calendar.

# Invariants

A duration 2 then B duration 3 yields earliest finish 5; cutoff 4 infeasible and no re-estimation.

# Integration

~~~text
Pinned dependency chain, durations and work calendar
   ↓
Exact earliest finish
   ↓
Schedule projection
~~~

# Scalability

Recompute scoped affected descendants.

# Determinism

Incremental result must equal full rebuild.

# Resource safety

Invalid cut yields safe diagnostic and no schedule mutation.

# Errors

InfeasibleDeadline and MissingCalendar.

# Serialization

Store frozen calendar, source duration and exact finish.

# Testing

**Proposed; NotRun.** Compute 5 and reject feasibility at 4 without changing source.
