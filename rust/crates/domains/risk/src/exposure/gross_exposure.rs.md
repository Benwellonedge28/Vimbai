<!-- Report gross exposure by denominator; planned design only, no implementation claimed. -->

# Ownership

This file owns report gross exposure by denominator for GrossSourceCut and Currency buckets.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Never net across units without authority

# Integration

~~~text
Scoped GrossSourceCut and Currency buckets
   ↓
Report gross exposure by denominator
   ↓
Authorized gross exposure review
~~~

# Scalability

Page indexed gross exposure records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior gross exposure status and immutable history.

# Serialization

Versioned scope, GrossSourceCut and Currency buckets, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Two currencies retain independent totals.
