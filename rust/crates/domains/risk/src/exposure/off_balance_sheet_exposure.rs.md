<!-- Keep accounting label distinct from amount units; planned design only, no implementation claimed. -->

# Ownership

This file owns keep accounting label distinct from amount units for ExposureCut and report basis.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Reporting classification no foreign-currency conversion

# Integration

~~~text
Scoped ExposureCut and report basis
   ↓
Keep accounting label distinct from amount units
   ↓
Authorized off balance sheet exposure review
~~~

# Scalability

Page indexed off balance sheet exposure records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior off balance sheet exposure status and immutable history.

# Serialization

Versioned scope, ExposureCut and report basis, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Denominations preserved.
