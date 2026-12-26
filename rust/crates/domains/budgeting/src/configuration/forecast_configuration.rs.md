<!-- Forecast interval evidence policy; planned design only, no implementation claimed. -->

# Ownership

This file owns qualification of interval and scenario graph inputs.

# Does not own

This file does not own inventing coverage estimates or performing ledger effects.

# Invariants

Point estimate survives missing interval evidence; cyclic dependent nodes fail whole scenario validation before evaluation.

# Integration

~~~text
Assumption editor and evidence owner
   ↓
Forecast interval evidence policy
   ↓
Scenario engine and forecast projection
~~~

# Scalability

Use bounded graph walk and report configured node budget.

# Determinism

Pin model revision and stable node order.

# Resource safety

Cancellation leaves prior published forecast intact.

# Errors

IntervalUnavailable, CyclicScenario.

# Serialization

Encode point, interval availability and qualified model evidence separately.

# Testing

**Proposed; NotRun.** USD100 fixed forecast has no invented ±10%; a cycle fails without node output.
