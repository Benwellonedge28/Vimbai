<!-- Check exact decision scope; planned design only, no implementation claimed. -->

# Ownership

This file owns check exact decision scope for RoleRev and ClaimId.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Authority proof cannot certify receipt

# Integration

~~~text
Scoped RoleRev and ClaimId
   ↓
Check exact decision scope
   ↓
Authorized claims authority review
~~~

# Scalability

Page indexed claims authority records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior claims authority status and immutable history.

# Serialization

Versioned scope, RoleRev and ClaimId, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** 80 approval no verified cash until independent observation.
