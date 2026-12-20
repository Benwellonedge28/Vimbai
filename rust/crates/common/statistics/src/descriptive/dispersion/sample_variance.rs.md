<!-- Exact sample variance denominator; planned design only, no implementation claimed. -->

# Ownership

This file owns sample-variance calculation for a scoped eligible sample.

# Does not own

This file does not own population variance convention or measuring downstream risk.

# Invariants

Use selected sample estimator with degrees-of-freedom denominator n−1 and squared unit. One point does not imply zero variance.

# Integration

~~~text
Qualified exact sample
   ↓
Exact sample variance denominator
   ↓
Descriptive report
~~~

# Scalability

Accumulate in bounded exact reductions.

# Determinism

Pin estimator policy, sample and typed unit.

# Resource safety

Check memory, denominator and exact arithmetic budget.

# Errors

InsufficientSample, UnitMismatch and PrecisionUnsupported differ.

# Serialization

Record sample count, exact result, estimation method and squared unit.

# Testing

**Proposed; NotRun.** For [1,3,5], sample variance is 4 in squared units; one eligible point is undefined.
