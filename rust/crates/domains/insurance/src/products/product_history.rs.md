<!-- Reproduce historical product quote inputs; planned design only, no implementation claimed. -->

# Ownership

This file owns reproduce historical product quote inputs for ProductId and recorded edition.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Do not recalc old offer using current config

# Integration

~~~text
Scoped ProductId and recorded edition
   ↓
Reproduce historical product quote inputs
   ↓
Authorized product history review
~~~

# Scalability

Page indexed product history records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior product history status and immutable history.

# Serialization

Versioned scope, ProductId and recorded edition, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Original100 preserved.
