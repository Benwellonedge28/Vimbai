<!-- Forward observation only as candidate evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns forward observation only as candidate evidence for ContributionEvidenceId, exact value and Book.

# Does not own

This file does not own grant issuance, payouts, Accounting recognition or Ledger posting.

# Invariants

A contribution fact cannot confirm recognition or posting

# Integration

~~~text
Scoped ContributionEvidenceId, exact value and Book
   ↓
Forward observation only as candidate evidence
   ↓
Authorized contribution fact review
~~~

# Scalability

Page indexed scoped contribution fact records at one immutable evidence cut.

# Determinism

Freeze scoped identifiers and owner-issued editions; distinguish historical and current authority.

# Resource safety

Recheck current actor grant before accessing linked records; disclose only approved data.

# Errors

MissingEvidence or ScopeConflict leaves prior contribution fact unchanged.

# Serialization

Versioned scope, ContributionEvidenceId, exact value and Book, evidence cutoff and disjoint qualification status.

# Testing

**Proposed; NotRun.** USD30 observed without Ledger receipt remains unposted.
