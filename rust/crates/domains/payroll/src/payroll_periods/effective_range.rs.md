<!-- Exact payroll-period membership; planned design only, no implementation claimed. -->

# Ownership

This file owns verify period bounds independent from HR scheduling intervals.

# Does not own

This file does not own finalizing or settling Payroll.

# Invariants

Approved seven inside original covered period; late approved additional hour is a separate request.

# Integration

~~~text
Period date bounds and HR time proof
   ↓
Exact payroll-period membership
   ↓
Input admission
~~~

# Scalability

Index windows per period scope.

# Determinism

Define effective endpoints under authorized calendar.

# Resource safety

Do not merge effective and recorded dates.

# Errors

PeriodCoverageMismatch.

# Serialization

Persist date bounds, calendar edition and originating evidence ref.

# Testing

**Proposed; NotRun.** Late accepted hour after cutoff cannot enter frozen period by default.
