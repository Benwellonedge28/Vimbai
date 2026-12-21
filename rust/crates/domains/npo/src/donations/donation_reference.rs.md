<!-- Resolve donation through scoped source ID; planned design only, no implementation claimed. -->

# Ownership

This file owns resolve donation through scoped source id for DonationId, BookId and external evidence ref.

# Does not own

This file does not own grant issuance, payouts, Accounting recognition or Ledger posting.

# Invariants

Correlation label not receipt proof or same-owner admission

# Integration

~~~text
Scoped DonationId, BookId and external evidence ref
   ↓
Resolve donation through scoped source ID
   ↓
Authorized donation reference review
~~~

# Scalability

Page indexed scoped donation reference records at one immutable evidence cut.

# Determinism

Freeze scoped identifiers and owner-issued editions; distinguish historical and current authority.

# Resource safety

Recheck current actor grant before accessing linked records; disclose only approved data.

# Errors

MissingEvidence or ScopeConflict leaves prior donation reference unchanged.

# Serialization

Versioned scope, DonationId, BookId and external evidence ref, evidence cutoff and disjoint qualification status.

# Testing

**Proposed; NotRun.** Replaying USD30 receipt resolves original reference.
