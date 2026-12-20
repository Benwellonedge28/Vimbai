<!-- Measured result versus forecast context; planned design only, no implementation claimed. -->

# Ownership

This file owns guard comparability based on exact context.

# Does not own

This file does not own authorizing action from a model.

# Invariants

Equal 12 with different period or unit incomparable; partial population cannot become complete.

# Integration

~~~text
Measured and forecast frame references
   ↓
Measured result versus forecast context
   ↓
Metrics qualification
~~~

# Scalability

Page coverage independently of metric value.

# Determinism

Pin role, unit, period and population signature.

# Resource safety

No activation or ledger from analytical output.

# Errors

IncomparableContext, PartialPopulation.

# Serialization

Store full scoped context and separate estimate/fact label.

# Testing

**Proposed; NotRun.** Compare 12/12 with different periods; no valid equivalent outcome.
