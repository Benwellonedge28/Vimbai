<!-- Compare stable restriction mappings during import; planned design only, no implementation claimed. -->

# Ownership

This file owns compare stable restriction mappings during import for RestrictionId, source registry cut and candidate mapping.

# Does not own

This file does not own grant issuance, payouts, Accounting recognition or Ledger posting.

# Invariants

Equal record counts cannot hide edited restriction

# Integration

~~~text
Scoped RestrictionId, source registry cut and candidate mapping
   ↓
Compare stable restriction mappings during import
   ↓
Authorized restriction registry review
~~~

# Scalability

Page indexed scoped restriction registry records at one immutable evidence cut.

# Determinism

Freeze scoped identifiers and owner-issued editions; distinguish historical and current authority.

# Resource safety

Recheck current actor grant before accessing linked records; disclose only approved data.

# Errors

MissingEvidence or ScopeConflict leaves prior restriction registry unchanged.

# Serialization

Versioned scope, RestrictionId, source registry cut and candidate mapping, evidence cutoff and disjoint qualification status.

# Testing

**Proposed; NotRun.** Changed binding blocks cutover.
