<!-- Tie payroll references to original obligation; planned design only, no implementation claimed. -->

# Ownership

This file owns tie payroll references to original obligation for PayrollEvidenceRef, candidate accrual and employee scope.

# Does not own

This file does not own physical operations, transactions, title enactment, Accounting recognition or Ledger posting.

# Invariants

Payroll output cannot duplicate the same recognized amount

# Integration

~~~text
Scoped PayrollEvidenceRef, candidate accrual and employee scope
   ↓
Tie payroll references to original obligation
   ↓
Authorized payroll reference review
~~~

# Scalability

Use scoped payroll reference indexes and bounded pages at a frozen evidence cutoff.

# Determinism

Freeze exact identifiers and qualified model or policy editions before comparisons.

# Resource safety

Verify authorized purpose and scope before accessing independent records.

# Errors

EvidenceMissing or ScopeConflict preserves previous payroll reference status.

# Serialization

Versioned scope, PayrollEvidenceRef, candidate accrual and employee scope, evidence cutoff and distinct qualification state.

# Testing

**Proposed; NotRun.** Linked obligation retains one basis.
