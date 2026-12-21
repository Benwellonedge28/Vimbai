<!-- Observed activity denominator qualification; planned design only, no implementation claimed. -->

# Ownership

This file owns typed observed capacity and compatible measure unit.

# Does not own

This file does not own booking absorption or inventing measured activity.

# Invariants

Keep budgeted overhead separate from qualified observed hours. Zero capacity is undefined.

# Integration

~~~text
Authorized measured activity owner
   ↓
Observed activity denominator qualification
   ↓
Overhead estimation and calculation
~~~

# Scalability

Aggregate one scoped complete measurement cut.

# Determinism

Pin measurement revision, units and exact rate numerator.

# Resource safety

No rounding via floats or implicit hour type conversion.

# Errors

UndefinedCapacity, UnitMismatch.

# Serialization

Emit denominator, unit and typed rate determination.

# Testing

**Proposed; NotRun.** USD84000 over 28000 machine-hours yields3/hour; zero hours gives undefined.
