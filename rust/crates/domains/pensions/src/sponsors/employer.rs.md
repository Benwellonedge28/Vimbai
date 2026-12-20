<!-- Tie deduction owner to exact employer scope; planned design only, no implementation claimed. -->

# Ownership

This file owns tie deduction owner to exact employer scope for EmployerRef and payroll evidence.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Corporate name not fund receipt

# Integration

~~~text
Scoped EmployerRef and payroll evidence
   ↓
Tie deduction owner to exact employer scope
   ↓
Authorized employer review
~~~

# Scalability

Page indexed employer records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior employer status and immutable history.

# Serialization

Versioned scope, EmployerRef and payroll evidence, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** 100 deduction held separate from80 confirmed.
