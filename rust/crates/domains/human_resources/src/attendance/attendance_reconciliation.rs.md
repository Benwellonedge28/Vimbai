<!-- Attendance source reconciliation by assignment; planned design only, no implementation claimed. -->

# Ownership

This file owns verify exact original worker-assignment proof before equality.

# Does not own

This file does not own substituting same hours across roles.

# Invariants

W1/A1 approval never qualifies W1/A2 despite hours equality.

# Integration

~~~text
Qualified approval and candidate input
   ↓
Attendance source reconciliation by assignment
   ↓
Payroll evidence validator
~~~

# Scalability

Page assignment-linked evidence.

# Determinism

Freeze source identity and cut.

# Resource safety

Reconciliation mismatch doesn't modify originals.

# Errors

AssignmentScopeMismatch.

# Serialization

Persist prior and candidate scope and typed mismatch.

# Testing

**Proposed; NotRun.** Swap A1 and A2, rejected.
