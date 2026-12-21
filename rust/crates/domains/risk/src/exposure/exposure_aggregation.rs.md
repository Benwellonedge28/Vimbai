<!-- Aggregate only compatible scoped rows; planned design only, no implementation claimed. -->

# Ownership

This file owns aggregate only compatible scoped rows for ApprovedGroup and currency matching basis.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

No assuming rate one

# Integration

~~~text
Scoped ApprovedGroup and currency matching basis
   ↓
Aggregate only compatible scoped rows
   ↓
Authorized exposure aggregation review
~~~

# Scalability

Page indexed exposure aggregation records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior exposure aggregation status and immutable history.

# Serialization

Versioned scope, ApprovedGroup and currency matching basis, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** USD/EUR each reported separately.
