<!-- Explain bound release intent references; planned design only, no implementation claimed. -->

# Ownership

This file owns explain bound release intent references for OriginalRestrictionId, candidate scope and owner approval proof.

# Does not own

This file does not own grant issuance, payouts, Accounting recognition or Ledger posting.

# Invariants

Approval from earlier authority edition is stale

# Integration

~~~text
Scoped OriginalRestrictionId, candidate scope and owner approval proof
   ↓
Explain bound release intent references
   ↓
Authorized release binding review
~~~

# Scalability

Page indexed scoped release binding records at one immutable evidence cut.

# Determinism

Freeze scoped identifiers and owner-issued editions; distinguish historical and current authority.

# Resource safety

Recheck current actor grant before accessing linked records; disclose only approved data.

# Errors

MissingEvidence or ScopeConflict leaves prior release binding unchanged.

# Serialization

Versioned scope, OriginalRestrictionId, candidate scope and owner approval proof, evidence cutoff and disjoint qualification status.

# Testing

**Proposed; NotRun.** Recorded old approval preserved without any new release state.
