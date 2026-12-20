<!-- Timesheet expected versus approved; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve observed, submitted and qualified time roles.

# Does not own

This file does not own approving or calculating payroll.

# Invariants

Scheduled8 not worked by inference, approved7 valid at original cut only.

# Integration

~~~text
Scoped time sheet and owner decision
   ↓
Timesheet expected versus approved
   ↓
Time review
~~~

# Scalability

Page exact time lines and state history.

# Determinism

Pin approval and time unit.

# Resource safety

Missing lines remain incomplete.

# Errors

TimesheetCoverageIncomplete.

# Serialization

Store distinct observed/submitted/approved references.

# Testing

**Proposed; NotRun.** Approved7 reproducible despite scheduled8.
