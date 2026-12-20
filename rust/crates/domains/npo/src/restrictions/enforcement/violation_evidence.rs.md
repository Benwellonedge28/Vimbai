<!-- Retain exact migration restriction discrepancies; planned design only, no implementation claimed. -->

# Ownership

This file owns retain exact migration restriction discrepancies for RestrictionId, observed difference and source cut.

# Does not own

This file does not own grant issuance, payouts, Accounting recognition or Ledger posting.

# Invariants

Do not clear restriction mismatch because counts match

# Integration

~~~text
Scoped RestrictionId, observed difference and source cut
   ↓
Retain exact migration restriction discrepancies
   ↓
Authorized violation evidence review
~~~

# Scalability

Page indexed scoped violation evidence records at one immutable evidence cut.

# Determinism

Freeze scoped identifiers and owner-issued editions; distinguish historical and current authority.

# Resource safety

Recheck current actor grant before accessing linked records; disclose only approved data.

# Errors

MissingEvidence or ScopeConflict leaves prior violation evidence unchanged.

# Serialization

Versioned scope, RestrictionId, observed difference and source cut, evidence cutoff and disjoint qualification status.

# Testing

**Proposed; NotRun.** Changed restriction blocks activation and retains original.
