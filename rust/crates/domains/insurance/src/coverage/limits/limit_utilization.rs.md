<!-- Read exact qualified utilized coverage; planned design only, no implementation claimed. -->

# Ownership

This file owns read exact qualified utilized coverage for ClaimDecisionCut and observed amounts.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Reviewed decision not receipt or payout

# Integration

~~~text
Scoped ClaimDecisionCut and observed amounts
   ↓
Read exact qualified utilized coverage
   ↓
Authorized limit utilization review
~~~

# Scalability

Page indexed limit utilization records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior limit utilization status and immutable history.

# Serialization

Versioned scope, ClaimDecisionCut and observed amounts, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Approved80 observed30 leaves50 unresolved.
