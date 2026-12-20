<!-- Forecast cash assumptions remain estimates; planned design only, no implementation claimed. -->

# Ownership

This file owns binding scheduled inputs and scenario assumptions to forecast editions.

# Does not own

This file does not own certifying current cash or causing payments.

# Invariants

Expected inflows remain estimates until separate owner evidence qualifies observed cash.

# Integration

~~~text
Scenario inputs and scoped forecast assumptions
   ↓
Forecast cash assumptions remain estimates
   ↓
Forecast display
~~~

# Scalability

Page independently qualified inputs.

# Determinism

Freeze cutoff, model version and assumption references.

# Resource safety

Suppress private source detail in shared summaries.

# Errors

MissingAssumption and ObservationUnavailable differ.

# Serialization

Persist forecast amounts and current observations independently.

# Testing

**Proposed; NotRun.** Expected USD20 increases only projected inflow; current available cash is unchanged.
