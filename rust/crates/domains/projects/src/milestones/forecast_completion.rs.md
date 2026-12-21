<!-- Qualified date forecast role; planned design only, no implementation claimed. -->

# Ownership

This file owns read planning finish separately from actual achievement.

# Does not own

This file does not own declaring completed status.

# Invariants

Uninterrupted A2 B3 yields forecast5; cutoff4 infeasible, not rewritten duration.

# Integration

~~~text
Scheduling context and predicted path outputs
   ↓
Qualified date forecast role
   ↓
Milestone planning view
~~~

# Scalability

Update affected forecast parts independently.

# Determinism

Pin same graph/calendar edition.

# Resource safety

No actual completion inference.

# Errors

ForecastPending, DeadlineInfeasible.

# Serialization

Keep forecast and actual result as disjoint roles.

# Testing

**Proposed; NotRun.** Forecast5 and timeline4 conflict without execution change.
