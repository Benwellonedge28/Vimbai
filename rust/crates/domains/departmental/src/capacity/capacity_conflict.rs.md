<!-- Overlapping assignment evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns detect competing share over verified time capacity.

# Does not own

This file does not own authorizing staff assignments.

# Invariants

0.6 plus 0.5 share cannot fit 1.0 during overlap 10:00–12:00.

# Integration

~~~text
Qualified capacity and assignment intervals
   ↓
Overlapping assignment evidence
   ↓
Approval planner
~~~

# Scalability

Compare scoped active interval partitions.

# Determinism

Freeze half-open bounds and units.

# Resource safety

Do not authorize conflicted assignments.

# Errors

CapacityConflict and UnknownCapacity.

# Serialization

Record scoped overlaps and exact shares.

# Testing

**Proposed; NotRun.** Two overlapping proposed assignments cannot both qualify.
