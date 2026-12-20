<!-- Preserve original qualified receipt issuer; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve original qualified receipt issuer for ReceiptSourceId, member scope and observed cut.

# Does not own

This file does not own grant issuance, payouts, Accounting recognition or Ledger posting.

# Invariants

Donation report amount cannot promote status to posted

# Integration

~~~text
Scoped ReceiptSourceId, member scope and observed cut
   ↓
Preserve original qualified receipt issuer
   ↓
Authorized donation source review
~~~

# Scalability

Page indexed scoped donation source records at one immutable evidence cut.

# Determinism

Freeze scoped identifiers and owner-issued editions; distinguish historical and current authority.

# Resource safety

Recheck current actor grant before accessing linked records; disclose only approved data.

# Errors

MissingEvidence or ScopeConflict leaves prior donation source unchanged.

# Serialization

Versioned scope, ReceiptSourceId, member scope and observed cut, evidence cutoff and disjoint qualification status.

# Testing

**Proposed; NotRun.** USD30 received and pending recognition independently visible.
