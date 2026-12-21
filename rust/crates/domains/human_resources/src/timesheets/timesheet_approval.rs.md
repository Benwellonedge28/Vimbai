<!-- Snapshot approval on documented source; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify approved7 and allow late separate correction only.

# Does not own

This file does not own writing Payroll historical run.

# Invariants

Independently approved +1 after cutoff never changes original seven approved entry for run.

# Integration

~~~text
Exact reviewed evidence and approver scope
   ↓
Snapshot approval on documented source
   ↓
Payroll time intake
~~~

# Scalability

Validate per scoped bundle.

# Determinism

Pin cutoff and approved edition.

# Resource safety

Keep schedule and report apart.

# Errors

ApprovalUnknown, CutMismatch.

# Serialization

Persist receipt and approved native time units.

# Testing

**Proposed; NotRun.** Approve seven at cutoff, late one stays independent.
