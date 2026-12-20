<!-- Bind capacity estimate to owner policy; planned design only, no implementation claimed. -->

# Ownership

This file owns bind capacity estimate to owner policy for CapacityRef and BookCut.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Estimation does not approve capacity use

# Integration

~~~text
Scoped CapacityRef and BookCut
   ↓
Bind capacity estimate to owner policy
   ↓
Authorized risk capacity review
~~~

# Scalability

Page indexed risk capacity records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior risk capacity status and immutable history.

# Serialization

Versioned scope, CapacityRef and BookCut, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Other Book's valid limit doesn't apply.
