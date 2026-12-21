<!-- Qualify offsets only among compatible amounts; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify offsets only among compatible amounts for OffsetEvidence and exact unit.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Numeric similarity not authorised netting

# Integration

~~~text
Scoped OffsetEvidence and exact unit
   ↓
Qualify offsets only among compatible amounts
   ↓
Authorized net exposure review
~~~

# Scalability

Page indexed net exposure records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior net exposure status and immutable history.

# Serialization

Versioned scope, OffsetEvidence and exact unit, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** EUR100 cannot offset USD100.
