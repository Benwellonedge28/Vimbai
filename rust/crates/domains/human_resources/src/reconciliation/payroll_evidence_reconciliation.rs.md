<!-- Scoped approved payroll input comparison; planned design only, no implementation claimed. -->

# Ownership

This file owns compare worker/assignment proofs at exact cut.

# Does not own

This file does not own qualifying payroll from totals.

# Invariants

Equal hours on A2 do not qualify A1 approval.

# Integration

~~~text
Original HR receipt and target input identity
   ↓
Scoped approved payroll input comparison
   ↓
Payroll reconciliation
~~~

# Scalability

Match stable pair keys per Book.

# Determinism

Freeze same-cut evidence.

# Resource safety

No scope guessing from worker name.

# Errors

AssignmentIdentityMismatch.

# Serialization

Store original source and target qualifiers.

# Testing

**Proposed; NotRun.** Switch to A2 with same count and block match.
