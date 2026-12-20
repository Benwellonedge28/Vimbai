<!-- Scope statistics access and exact aggregation; planned design only, no implementation claimed. -->

# Ownership

This file owns scope statistics access and exact aggregation for StatCut and recipient grant revision.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Even metadata withheld for revoked protected report

# Integration

~~~text
Scoped StatCut and recipient grant revision
   ↓
Scope statistics access and exact aggregation
   ↓
Authorized membership statistics review
~~~

# Scalability

Page indexed membership statistics records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior membership statistics status and immutable history.

# Serialization

Versioned scope, StatCut and recipient grant revision, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Revocation blocks protected counts.
