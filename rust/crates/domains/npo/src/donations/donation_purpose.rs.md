<!-- Bind donation restrictions to stated programme; planned design only, no implementation claimed. -->

# Ownership

This file owns bind donation restrictions to stated programme for DonationRef, purpose and restriction edition.

# Does not own

This file does not own grant issuance, payouts, Accounting recognition or Ledger posting.

# Invariants

Do not route a restriction to other programme without evidence

# Integration

~~~text
Scoped DonationRef, purpose and restriction edition
   ↓
Bind donation restrictions to stated programme
   ↓
Authorized donation purpose review
~~~

# Scalability

Page indexed scoped donation purpose records at one immutable evidence cut.

# Determinism

Freeze scoped identifiers and owner-issued editions; distinguish historical and current authority.

# Resource safety

Recheck current actor grant before accessing linked records; disclose only approved data.

# Errors

MissingEvidence or ScopeConflict leaves prior donation purpose unchanged.

# Serialization

Versioned scope, DonationRef, purpose and restriction edition, evidence cutoff and disjoint qualification status.

# Testing

**Proposed; NotRun.** Funds for A remain unavailable for B.
