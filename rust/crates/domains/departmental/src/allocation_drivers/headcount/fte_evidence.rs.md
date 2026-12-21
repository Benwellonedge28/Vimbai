<!-- Evidence-backed FTE; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify exact time-based staffing measure.

# Does not own

This file does not own creating HR assignments or posting.

# Invariants

18 approved hours with documented 36-hour schedule yields 0.5; no assumed full-time fallback.

# Integration

~~~text
HR approved hours and schedule revision
   ↓
Evidence-backed FTE
   ↓
Costing driver lookup
~~~

# Scalability

Page scoped workers at same period.

# Determinism

Pin exact unit and schedule.

# Resource safety

Missing schedule leaves FTE unavailable.

# Errors

ScheduleMissing and BasisMismatch.

# Serialization

Keep numerator, denominator and owner refs.

# Testing

**Proposed; NotRun.** 18/36 gives 0.5; missing denominator never gives 1.
