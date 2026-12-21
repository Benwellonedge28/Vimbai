<!-- Distinguish beneficiary restriction and audience grant; planned design only, no implementation claimed. -->

# Ownership

This file owns distinguish beneficiary restriction and audience grant for BeneficiaryScope and restrictive terms edition.

# Does not own

This file does not own grant issuance, payouts, Accounting recognition or Ledger posting.

# Invariants

Programme eligibility does not grant identity disclosure

# Integration

~~~text
Scoped BeneficiaryScope and restrictive terms edition
   ↓
Distinguish beneficiary restriction and audience grant
   ↓
Authorized beneficiary restriction review
~~~

# Scalability

Page indexed scoped beneficiary restriction records at one immutable evidence cut.

# Determinism

Freeze scoped identifiers and owner-issued editions; distinguish historical and current authority.

# Resource safety

Recheck current actor grant before accessing linked records; disclose only approved data.

# Errors

MissingEvidence or ScopeConflict leaves prior beneficiary restriction unchanged.

# Serialization

Versioned scope, BeneficiaryScope and restrictive terms edition, evidence cutoff and disjoint qualification status.

# Testing

**Proposed; NotRun.** Revoked export scope suppresses identities but preserves counts.
