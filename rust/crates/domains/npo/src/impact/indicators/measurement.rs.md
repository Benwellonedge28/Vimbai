<!-- Programme measurement coverage; planned design only, no implementation claimed. -->

# Ownership

This file owns representing qualified observed measurement values separately from absent data.

# Does not own

This file does not own evaluating attribution or confirming donor delivery.

# Invariants

Absent observations do not mean zero; a real measured zero requires a qualified sampled result and period.

# Integration

~~~text
Scoped observation and measurement definition
   ↓
Programme measurement coverage
   ↓
Programme impact analysis
~~~

# Scalability

Stream a scoped eligible cohort with bounded aggregation budget.

# Determinism

Pin indicator and observation cutoff.

# Resource safety

Minimize disclosable participant fields.

# Errors

MissingObservation, IncompleteCoverage and VerifiedZero remain distinct.

# Serialization

Store typed presence, unit, coverage and observation refs.

# Testing

**Proposed; NotRun.** No observation cannot yield zero-impact success; confirmed zero is accepted only from qualifying observation.
