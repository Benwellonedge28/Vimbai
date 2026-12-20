<!-- Separate payroll context and funded proof; planned design only, no implementation claimed. -->

# Ownership

This file owns separate payroll context and funded proof for ContributionCut and distinct receipt sources.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Deduction is not fund receipt

# Integration

~~~text
Scoped ContributionCut and distinct receipt sources
   ↓
Separate payroll context and funded proof
   ↓
Authorized context review
~~~

# Scalability

Page indexed context records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior context status and immutable history.

# Serialization

Versioned scope, ContributionCut and distinct receipt sources, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** 100 deduction,80 observed,20 open.
