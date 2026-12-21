<!-- Bind approval scope to edition digest; planned design only, no implementation claimed. -->

# Ownership

This file owns bind approval scope to edition digest for R1/R2 ReportRevision and evidence difference.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

R1 approval cannot apply to R2

# Integration

~~~text
Scoped R1/R2 ReportRevision and evidence difference
   ↓
Bind approval scope to edition digest
   ↓
Authorized revision review
~~~

# Scalability

Page indexed revision records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior revision status and immutable history.

# Serialization

Versioned scope, R1/R2 ReportRevision and evidence difference, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Material R2 stays blocked.
