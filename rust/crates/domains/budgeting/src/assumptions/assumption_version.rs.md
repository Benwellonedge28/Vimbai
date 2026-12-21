<!-- Forecast assumptions pin; planned design only, no implementation claimed. -->

# Ownership

This file owns immutable exact input edition and dependency graph ref.

# Does not own

This file does not own disbursing funds, initiating payment, posting journals or replacing owner authority.

# Invariants

Scenario references qualifying assumption revision only; reject cyclic model before evaluating any node.

# Integration

~~~text
Approved point inputs
   ↓
Forecast assumptions pin
   ↓
Forecast evaluator
~~~

# Scalability

Bound work by scoped records and stable continuation; no implicit total cap.

# Determinism

Pin Book, effective cut, configuration and owner evidence before evaluating.

# Resource safety

Use exact arithmetic, honor cancellation and preserve previous durable state.

# Errors

WrongScope, UnverifiedEvidence, Incomplete when corresponding qualification fails.

# Serialization

assumption_rev and evidence class for intervals

# Testing

**Proposed; NotRun.** USD100 point estimate has no confidence interval; cyclic input returns cycle and no output.
