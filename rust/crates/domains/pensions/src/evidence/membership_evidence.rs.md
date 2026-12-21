<!-- Keep membership proof and amount attribution tied; planned design only, no implementation claimed. -->

# Ownership

This file owns keep membership proof and amount attribution tied for MemberId, original agreement and source cut.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Do not alter accepted historical mapping

# Integration

~~~text
Scoped MemberId, original agreement and source cut
   ↓
Keep membership proof and amount attribution tied
   ↓
Authorized membership evidence review
~~~

# Scalability

Page indexed membership evidence records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior membership evidence status and immutable history.

# Serialization

Versioned scope, MemberId, original agreement and source cut, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Swapped mapped member holds candidate.
