<!-- Read catalogue at selected version; planned design only, no implementation claimed. -->

# Ownership

This file owns read catalogue at selected version for ProductCut and issuer scope.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Latest terms do not overwrite quotes

# Integration

~~~text
Scoped ProductCut and issuer scope
   ↓
Read catalogue at selected version
   ↓
Authorized product catalogue review
~~~

# Scalability

Page indexed product catalogue records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior product catalogue status and immutable history.

# Serialization

Versioned scope, ProductCut and issuer scope, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Earlier100 remains visible.
