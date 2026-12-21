<!-- Record committed capital separately from observed funding; planned design only, no implementation claimed. -->

# Ownership

This file owns record committed capital separately from observed funding for CommitmentClauseRef, amount basis and observed receipt refs.

# Does not own

This file does not own grant issuance, payouts, Accounting recognition or Ledger posting.

# Invariants

Commitment and partner loan cannot be declared received capital

# Integration

~~~text
Scoped CommitmentClauseRef, amount basis and observed receipt refs
   ↓
Record committed capital separately from observed funding
   ↓
Authorized capital obligation review
~~~

# Scalability

Page indexed scoped capital obligation records at one immutable evidence cut.

# Determinism

Freeze scoped identifiers and owner-issued editions; distinguish historical and current authority.

# Resource safety

Recheck current actor grant before accessing linked records; disclose only approved data.

# Errors

MissingEvidence or ScopeConflict leaves prior capital obligation unchanged.

# Serialization

Versioned scope, CommitmentClauseRef, amount basis and observed receipt refs, evidence cutoff and disjoint qualification status.

# Testing

**Proposed; NotRun.** USD100 aimed, USD60 observed, USD40 still open and loan separate.
