<!-- Evaluate only covered actuals; planned design only, no implementation claimed. -->

# Ownership

This file owns Qualified prediction error.

# Does not own

This file does not own Claiming cash availability.

# Invariants

Missing independently observed actual remains unavailable rather than zero error.

# Integration

~~~text
Frozen prior forecast and actuals
   ↓
Evaluate only covered actuals
   ↓
Decision analytics
~~~

# Scalability

Page aligned dates.

# Determinism

Pin error definition.

# Resource safety

No guessed actuals.

# Errors

ActualUnavailable.

# Serialization

Scenario, observation and exact difference.

# Testing

**Proposed; NotRun.**  USD20 forecast and unknown actual => no accuracy figure.
