<!-- Track service in exact versioned date units; planned design only, no implementation claimed. -->

# Ownership

This file owns track service in exact versioned date units for ServiceInterval and source programme.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

No automatic sum of overlapping intervals

# Integration

~~~text
Scoped ServiceInterval and source programme
   ↓
Track service in exact versioned date units
   ↓
Authorized quantities review
~~~

# Scalability

Page indexed quantities records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior quantities status and immutable history.

# Serialization

Versioned scope, ServiceInterval and source programme, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Two six-month calendar records remain independent.
