<!-- Missing attendance as unknown evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns identify uncovered planning/attendance scope without adverse inference.

# Does not own

This file does not own classifying absence or applying action.

# Invariants

Forecast 11 and qualified observed appointments9 gives planned gap2, missing attendance remains unknown.

# Integration

~~~text
Forecast, observed appointment count and coverage proofs
   ↓
Missing attendance as unknown evidence
   ↓
Roster planning
~~~

# Scalability

Page qualified observations separately from plans.

# Determinism

Freeze periods and units.

# Resource safety

No affected worker flags based on missing capture.

# Errors

CoverageUnknown, DifferentPopulation.

# Serialization

Keep proposed and observed role totals separately.

# Testing

**Proposed; NotRun.** Missing attendance does not change worker absence status.
