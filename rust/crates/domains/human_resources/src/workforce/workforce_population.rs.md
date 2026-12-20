<!-- Observed population vs projected headcount; planned design only, no implementation claimed. -->

# Ownership

This file owns build covered qualified appointment count.

# Does not own

This file does not own treating missing attendance as adverse indicator.

# Invariants

Forecast 11 and nine qualified appointments show observed9 and projected gap2.

# Integration

~~~text
Qualified appointment sample and versioned forecast
   ↓
Observed population vs projected headcount
   ↓
Workforce planning
~~~

# Scalability

Page scoped count inputs and expose coverage.

# Determinism

Freeze population, period and proof cut.

# Resource safety

No absence inference from missing data.

# Errors

PartialCoverage, PopulationMismatch.

# Serialization

Persist observed/forecast measures with separate refs.

# Testing

**Proposed; NotRun.** Drop attendance input; 9/11 separation remains.
