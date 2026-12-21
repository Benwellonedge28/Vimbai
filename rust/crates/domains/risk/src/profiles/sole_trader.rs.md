<!-- Preserve sole-trader risk policy selection; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve sole-trader risk policy selection for BookRef and business policy edition.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Do not assume Personal default

# Integration

~~~text
Scoped BookRef and business policy edition
   ↓
Preserve sole-trader risk policy selection
   ↓
Authorized sole trader review
~~~

# Scalability

Page indexed sole trader records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior sole trader status and immutable history.

# Serialization

Versioned scope, BookRef and business policy edition, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Same value maps to own scoped limit.
