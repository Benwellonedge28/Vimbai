<!-- Shift plan independent of work; planned design only, no implementation claimed. -->

# Ownership

This file owns represent qualified scheduled assignment interval.

# Does not own

This file does not own asserting worked duration.

# Invariants

Eight-hour scheduled assignment cannot qualify attendance or increase approved seven.

# Integration

~~~text
Approved shift and assignment evidence
   ↓
Shift plan independent of work
   ↓
Roster and time views
~~~

# Scalability

Page scoped schedules per Book.

# Determinism

Pin schedule edition and endpoint timezone.

# Resource safety

No Payroll input from shift by itself.

# Errors

ScheduleCoverageUnknown.

# Serialization

Store scheduled duration and distinct approved refs.

# Testing

**Proposed; NotRun.** Verify assignment8 + approved7 sends seven only.
