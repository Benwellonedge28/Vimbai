<!-- Forecast and observed appointments; planned design only, no implementation claimed. -->

# Ownership

This file owns project independently qualified measures.

# Does not own

This file does not own changing jobs, adverse action or approving forecasts.

# Invariants

Plan 11 and observed nine qualified leave projected gap two; missing attendance is not absence.

# Integration

~~~text
Forecast revision, appointment owner coverage
   ↓
Forecast and observed appointments
   ↓
Workforce planning view
~~~

# Scalability

Stream authorized forecast employee-free partitions.

# Determinism

Bind same counting basis, cut and scope.

# Resource safety

No status flags from incomplete attendance.

# Errors

ForecastIncomparable and CoverageUnknown.

# Serialization

Keep observed count, plan and exact gap separate.

# Testing

**Proposed; NotRun.** Assert 9 observed and projected gap 2 without action.
