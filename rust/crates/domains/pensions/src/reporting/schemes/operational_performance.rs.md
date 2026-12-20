<!-- Separate aggregate report readiness and permission; planned design only, no implementation claimed. -->

# Ownership

This file owns separate aggregate report readiness and permission for SnapshotId and current release scope.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Prior review cannot authorize revoked viewer

# Integration

~~~text
Scoped SnapshotId and current release scope
   ↓
Separate aggregate report readiness and permission
   ↓
Authorized operational performance review
~~~

# Scalability

Page indexed operational performance records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior operational performance status and immutable history.

# Serialization

Versioned scope, SnapshotId and current release scope, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** No title or payload delivered.
