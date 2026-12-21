<!-- Distinguish qualifying receipt evidence and pledge; planned design only, no implementation claimed. -->

# Ownership

This file owns distinguish qualifying receipt evidence and pledge for DonationIntent, source receipt and authorized scope.

# Does not own

This file does not own grant issuance, payouts, Accounting recognition or Ledger posting.

# Invariants

Due pledge alone fails receipt qualification

# Integration

~~~text
Scoped DonationIntent, source receipt and authorized scope
   ↓
Distinguish qualifying receipt evidence and pledge
   ↓
Authorized donation validation review
~~~

# Scalability

Page indexed scoped donation validation records at one immutable evidence cut.

# Determinism

Freeze scoped identifiers and owner-issued editions; distinguish historical and current authority.

# Resource safety

Recheck current actor grant before accessing linked records; disclose only approved data.

# Errors

MissingEvidence or ScopeConflict leaves prior donation validation unchanged.

# Serialization

Versioned scope, DonationIntent, source receipt and authorized scope, evidence cutoff and disjoint qualification status.

# Testing

**Proposed; NotRun.** Confirm only evidenced USD30, not USD100.
