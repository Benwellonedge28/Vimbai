<!-- Record awarded observed and open separately; planned design only, no implementation claimed. -->

# Ownership

This file owns record awarded observed and open separately for BenefitCut and approval/receipt evidence.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Paid not inferred from posting

# Integration

~~~text
Scoped BenefitCut and approval/receipt evidence
   ↓
Record awarded observed and open separately
   ↓
Authorized benefit summary review
~~~

# Scalability

Page indexed benefit summary records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior benefit summary status and immutable history.

# Serialization

Versioned scope, BenefitCut and approval/receipt evidence, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** 60 approved,40 received,20 pending.
