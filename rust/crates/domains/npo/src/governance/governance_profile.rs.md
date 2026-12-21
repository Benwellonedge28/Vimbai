<!-- Bind governance context to board edition; planned design only, no implementation claimed. -->

# Ownership

This file owns bind governance context to board edition for OrgRef, BoardEdition and decision authority.

# Does not own

This file does not own grant issuance, payouts, Accounting recognition or Ledger posting.

# Invariants

Profile association does not authorize a release

# Integration

~~~text
Scoped OrgRef, BoardEdition and decision authority
   ↓
Bind governance context to board edition
   ↓
Authorized governance profile review
~~~

# Scalability

Page indexed scoped governance profile records at one immutable evidence cut.

# Determinism

Freeze scoped identifiers and owner-issued editions; distinguish historical and current authority.

# Resource safety

Recheck current actor grant before accessing linked records; disclose only approved data.

# Errors

MissingEvidence or ScopeConflict leaves prior governance profile unchanged.

# Serialization

Versioned scope, OrgRef, BoardEdition and decision authority, evidence cutoff and disjoint qualification status.

# Testing

**Proposed; NotRun.** Former signer rejected on new edition.
