<!-- Classify observation qualification; planned design only, no implementation claimed. -->

# Ownership

This file owns Separate stale readings and forecast metadata from confirmed condition.

# Does not own

This file does not own Diagnosis or action approval.

# Invariants

Forecast does not establish an actual observed defect

# Integration

~~~text
Condition observation and policy
   ↓
Classify observation qualification
   ↓
Maintenance assessment read model
~~~

# Scalability

Select measurements by scoped time pages

# Determinism

Pin freshness cutoff

# Resource safety

No launching maintenance jobs from assessment

# Errors

Stale observation distinct from abnormal qualified

# Serialization

Observation time and freshness status

# Testing

**Proposed; NotRun.** Stale high reading plus forecast remains advisory
