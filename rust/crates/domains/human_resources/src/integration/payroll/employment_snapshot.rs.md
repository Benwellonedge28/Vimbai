<!-- HR-to-Payroll employment snapshot; planned design only, no implementation claimed. -->

# Ownership

This file owns bind active employment evidence to original payroll worker scope.

# Does not own

This file does not own admitting a payroll run or posting.

# Invariants

Real appointment alone does not establish qualified Payroll worker result.

# Integration

~~~text
Authorized employment read and optional payroll lookup
   ↓
HR-to-Payroll employment snapshot
   ↓
Payroll intake
~~~

# Scalability

Read per worker/Book partition.

# Determinism

Pin employment and applicable version cut.

# Resource safety

No account or attendance inferred.

# Errors

EmploymentEvidenceMissing, PayrollUnverified.

# Serialization

Keep independently typed HR and payroll refs.

# Testing

**Proposed; NotRun.** Appointment with no run receipt remains payroll unverified.
