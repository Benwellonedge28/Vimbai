<!-- Resolve product labels by exact version; planned design only, no implementation claimed. -->

# Ownership

This file owns resolve product labels by exact version for CategoryKey and issuer scope.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

No automatic category fallback

# Integration

~~~text
Scoped CategoryKey and issuer scope
   ↓
Resolve product labels by exact version
   ↓
Authorized product category review
~~~

# Scalability

Page indexed product category records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior product category status and immutable history.

# Serialization

Versioned scope, CategoryKey and issuer scope, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Unavailable mapping records unknown.
