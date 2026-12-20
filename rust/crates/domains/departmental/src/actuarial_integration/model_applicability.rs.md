<!-- Forecast and measurement applicability; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify model vs observation comparison.

# Does not own

This file does not own endorsing scenario or changing operations.

# Invariants

Forecast 12 and measured 12 with different period/unit are not comparable; missing population produces partial coverage.

# Integration

~~~text
Forecast edition and qualified measurement population
   ↓
Forecast and measurement applicability
   ↓
Departmental analytical view
~~~

# Scalability

Page exact frame by interval.

# Determinism

Compare population, period and exact unit.

# Resource safety

Do not promote advice to owner decision.

# Errors

Incomparable, CoverageIncomplete.

# Serialization

Preserve both roles, periods and units.

# Testing

**Proposed; NotRun.** Equal numerical values at different basis stay incomparable.
