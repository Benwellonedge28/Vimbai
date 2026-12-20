<!-- Approved rather than scheduled hours; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify exact HR time inputs.

# Does not own

This file does not own calculating employer liability or editing payroll run.

# Invariants

Eight scheduled and seven approved yields seven hours Payroll input only under matching scope.

# Integration

~~~text
Approved time receipt, worker, assignment and period
   ↓
Approved rather than scheduled hours
   ↓
Payroll input admission
~~~

# Scalability

Page covered approved intervals.

# Determinism

Pin effective/known cuts and unit.

# Resource safety

Missing approvals never become zero or scheduled fallback.

# Errors

ApprovalMissing and ScopeMismatch.

# Serialization

Separate scheduled/observed/approved measures.

# Testing

**Proposed; NotRun.** Verify Payroll handoff receives seven, not eight.
