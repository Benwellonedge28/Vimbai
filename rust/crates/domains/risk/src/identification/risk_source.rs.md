<!-- Attribute immutable source record to exact risk ID; planned design only, no implementation claimed. -->

# Ownership

This file owns attribute immutable source record to exact risk id for SourceRef and recorded cut.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

No matching by totals or display names

# Integration

~~~text
Scoped SourceRef and recorded cut
   ↓
Attribute immutable source record to exact risk ID
   ↓
Authorized risk source review
~~~

# Scalability

Page indexed risk source records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior risk source status and immutable history.

# Serialization

Versioned scope, SourceRef and recorded cut, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Swapped evidential sources fail recovery.
