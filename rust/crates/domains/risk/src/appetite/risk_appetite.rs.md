<!-- Read explicit approved appetite by Book; planned design only, no implementation claimed. -->

# Ownership

This file owns read explicit approved appetite by book for AppetiteRevision and authorized scope.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

No threshold inheritance across Books

# Integration

~~~text
Scoped AppetiteRevision and authorized scope
   ↓
Read explicit approved appetite by Book
   ↓
Authorized risk appetite review
~~~

# Scalability

Page indexed risk appetite records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior risk appetite status and immutable history.

# Serialization

Versioned scope, AppetiteRevision and authorized scope, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Same exposure tested separately.
