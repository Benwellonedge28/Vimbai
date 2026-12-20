<!-- Distinguish category from limit; planned design only, no implementation claimed. -->

# Ownership

This file owns distinguish category from limit for CoverageKind and LimitStatus.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Classification does not create positive coverage

# Integration

~~~text
Scoped CoverageKind and LimitStatus
   ↓
Distinguish category from limit
   ↓
Authorized coverage category review
~~~

# Scalability

Page indexed coverage category records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior coverage category status and immutable history.

# Serialization

Versioned scope, CoverageKind and LimitStatus, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Explicit zero distinguished from missing.
