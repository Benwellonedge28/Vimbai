<!-- Expose pledged verified and open separately; planned design only, no implementation claimed. -->

# Ownership

This file owns expose pledged verified and open separately for DonationCut, verified receipts and expected face value.

# Does not own

This file does not own grant issuance, payouts, Accounting recognition or Ledger posting.

# Invariants

Status changes require confirmed evidence, not time elapsing

# Integration

~~~text
Scoped DonationCut, verified receipts and expected face value
   ↓
Expose pledged verified and open separately
   ↓
Authorized donation status review
~~~

# Scalability

Page indexed scoped donation status records at one immutable evidence cut.

# Determinism

Freeze scoped identifiers and owner-issued editions; distinguish historical and current authority.

# Resource safety

Recheck current actor grant before accessing linked records; disclose only approved data.

# Errors

MissingEvidence or ScopeConflict leaves prior donation status unchanged.

# Serialization

Versioned scope, DonationCut, verified receipts and expected face value, evidence cutoff and disjoint qualification status.

# Testing

**Proposed; NotRun.** USD100 due without receipt shows zero verified and USD100 open.
