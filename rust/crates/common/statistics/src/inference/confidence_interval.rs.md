<!-- Qualified inference interval evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns attaching method assumptions and coverage level to an interval result.

# Does not own

This file does not own declaring causal effect or asserting probability a fixed null is true.

# Invariants

A named method and qualified sample are required. Unavailable bounds cannot become zero uncertainty.

# Integration

~~~text
Qualified estimate and applicable inference method
   ↓
Qualified inference interval evidence
   ↓
Inference result reader
~~~

# Scalability

Evaluate bounded estimates independently of raw record count.

# Determinism

Pin estimator, coverage and applicable degrees of freedom.

# Resource safety

Suppress unrelated sample details in shared output.

# Errors

AssumptionsUnsupported and BoundsUnavailable differ.

# Serialization

Carry method, level, units, bounds and completeness.

# Testing

**Proposed; NotRun.** Incomplete pair coverage remains visible; an unsupported level does not yield a numeric interval.
