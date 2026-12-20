<!-- Attendance evidence role split; planned design only, no implementation claimed. -->

# Ownership

This file owns project observed hours, scheduled hours and approved hours distinctly.

# Does not own

This file does not own assuming schedules are hours worked.

# Invariants

Eight scheduled and seven approved yields seven only for qualified Payroll handoff.

# Integration

~~~text
Schedule and approved attendance ledger evidence
   ↓
Attendance evidence role split
   ↓
Time approval view
~~~

# Scalability

Page covered exact durations.

# Determinism

Pin cut and scope.

# Resource safety

Do not promote missing clock coverage to zero.

# Errors

CoverageIncomplete.

# Serialization

Record qualified roles and native duration unit.

# Testing

**Proposed; NotRun.** Schedule8 plus actual approval7 remains separate.
