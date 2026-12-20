<!-- Exact overtime evidence provenance; planned design only, no implementation claimed. -->

# Ownership

This file owns validate assignment-scoped approved time reference.

# Does not own

This file does not own computing payroll gross.

# Invariants

W1/A1 approval cannot qualify identical duration on A2.

# Integration

~~~text
Approved overtime and original worker/assignment
   ↓
Exact overtime evidence provenance
   ↓
Payroll input gate
~~~

# Scalability

Batch refs by scoped worker.

# Determinism

Match exact assignment/hour units and original cut.

# Resource safety

Prevent cross-assignment aggregation.

# Errors

AssignmentMismatch.

# Serialization

Keep original approval ref, evidence cut and exact duration.

# Testing

**Proposed; NotRun.** Substitute A2 with equal total and fail eligibility.
