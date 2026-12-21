<!-- Publish only qualified and currently permitted scope; planned design only, no implementation claimed. -->

# Ownership

This file owns publish only qualified and currently permitted scope for MemberYear, ReportEdition and current grant.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Archived approval cannot license current disclosure

# Integration

~~~text
Scoped MemberYear, ReportEdition and current grant
   ↓
Publish only qualified and currently permitted scope
   ↓
Authorized annual summary review
~~~

# Scalability

Page indexed annual summary records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior annual summary status and immutable history.

# Serialization

Versioned scope, MemberYear, ReportEdition and current grant, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Revoked audience sees no metadata.
