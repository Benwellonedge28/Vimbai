<!-- Scoped action approval validation; planned design only, no implementation claimed. -->

# Ownership

This file owns check worker, assignment, purpose and revision against owner receipt.

# Does not own

This file does not own admitting Payroll directly.

# Invariants

Approval for W1/A1 doesn't apply to matching-hours A2.

# Integration

~~~text
Original edited work and scope-bound approval
   ↓
Scoped action approval validation
   ↓
HR validation guard
~~~

# Scalability

Verify bounded scoped approval sets.

# Determinism

Pin semantic digest and live approval authority.

# Resource safety

Do not reveal protected context upon denial.

# Errors

ApprovalScopeConflict.

# Serialization

Store request/approval references and exact outcome class.

# Testing

**Proposed; NotRun.** Mismatched assignment refuses despite amount equality.
