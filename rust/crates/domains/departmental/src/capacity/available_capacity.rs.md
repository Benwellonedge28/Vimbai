<!-- Verified assignment capacity; planned design only, no implementation claimed. -->

# Ownership

This file owns project scoped resource availability.

# Does not own

This file does not own assigning workforce or approving overtime.

# Invariants

1.0 resource units cannot cover concurrent approved claims 0.6 and 0.5.

# Integration

~~~text
Authorized capacity and overlapping claims
   ↓
Verified assignment capacity
   ↓
Assignment planner
~~~

# Scalability

Partition by resource/time window.

# Determinism

Use exact ratios and effective boundaries.

# Resource safety

Unknown availability doesn't become free capacity.

# Errors

CapacityConflict, CoverageUnknown.

# Serialization

Carry explicit period, exact units and evidence.

# Testing

**Proposed; NotRun.** Check combined 1.1 demand remains conflicted.
