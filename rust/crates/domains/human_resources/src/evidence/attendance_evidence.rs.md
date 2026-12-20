<!-- Original attendance evidence cut; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify approved hours independent of plan/late correction.

# Does not own

This file does not own calculating pay or changing past run.

# Invariants

Seven approved at cutoff with eight scheduled; later +1 remains adjustment evidence only.

# Integration

~~~text
Scheduled and approved records plus source cut
   ↓
Original attendance evidence cut
   ↓
Payroll evidence intake
~~~

# Scalability

Page source witnesses under one scoped cut.

# Determinism

Freeze approval edition and unit.

# Resource safety

No fallback from scheduled value.

# Errors

ApprovedHoursUnverified.

# Serialization

Preserve observed and approved roles with exact refs.

# Testing

**Proposed; NotRun.** At original cut payroll input seven.
