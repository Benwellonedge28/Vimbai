<!-- Comparable measurement frames; planned design only, no implementation claimed. -->

# Ownership

This file owns bind driver observations to exact population and period.

# Does not own

This file does not own interpreting scenario as fact.

# Invariants

Two results of 12 in different periods/units cannot compare; incomplete coverage explicit.

# Integration

~~~text
Measurement references and frozen applicability period
   ↓
Comparable measurement frames
   ↓
Benchmark comparison
~~~

# Scalability

Batch by scoped measurement frame.

# Determinism

Use exact time and unit equivalence.

# Resource safety

Missing coverage stays incomplete, not extrapolated.

# Errors

PeriodMismatch, CoverageIncomplete.

# Serialization

Maintain date bounds and denominator independently.

# Testing

**Proposed; NotRun.** Hold equal digits at different periods; no qualification.
