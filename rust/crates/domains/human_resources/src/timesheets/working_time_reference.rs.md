<!-- Original approved duration reference; planned design only, no implementation claimed. -->

# Ownership

This file owns reference seven approved hours by exact immutable ID.

# Does not own

This file does not own turning scheduled time into pay.

# Invariants

Get seven from approved proof not scheduled8, keep late +1 distinct.

# Integration

~~~text
Approved source record and proposed period
   ↓
Original approved duration reference
   ↓
Payroll time envelope
~~~

# Scalability

Resolve exact refs by scope.

# Determinism

Pin original effective cut, never latest record.

# Resource safety

Missing duration unqualified not zero.

# Errors

WorkingTimeEvidenceMissing.

# Serialization

Store scoped owner ref and duration unit.

# Testing

**Proposed; NotRun.** 7 retained on earlier report despite late separate hour.
