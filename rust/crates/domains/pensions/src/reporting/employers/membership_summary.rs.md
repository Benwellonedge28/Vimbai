<!-- Report authorized aggregates and hide identities; planned design only, no implementation claimed. -->

# Ownership

This file owns report authorized aggregates and hide identities for EmployerScope, PeriodCut and reader clearance.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Grant revocation prevents data release

# Integration

~~~text
Scoped EmployerScope, PeriodCut and reader clearance
   ↓
Report authorized aggregates and hide identities
   ↓
Authorized membership summary review
~~~

# Scalability

Page indexed membership summary records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior membership summary status and immutable history.

# Serialization

Versioned scope, EmployerScope, PeriodCut and reader clearance, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Prepared summary cannot show protected names.
