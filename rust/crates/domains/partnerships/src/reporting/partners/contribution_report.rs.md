<!-- Show verified capital separately from commitments and loans; planned design only, no implementation claimed. -->

# Ownership

This file owns show verified capital separately from commitments and loans for Scoped post-free contribution cut, commitments and independent cash evidence.

# Does not own

This file does not own grant issuance, payouts, Accounting recognition or Ledger posting.

# Invariants

A partner loan never raises paid capital

# Integration

~~~text
Scoped Scoped post-free contribution cut, commitments and independent cash evidence
   ↓
Show verified capital separately from commitments and loans
   ↓
Authorized contribution report review
~~~

# Scalability

Page indexed scoped contribution report records at one immutable evidence cut.

# Determinism

Freeze scoped identifiers and owner-issued editions; distinguish historical and current authority.

# Resource safety

Recheck current actor grant before accessing linked records; disclose only approved data.

# Errors

MissingEvidence or ScopeConflict leaves prior contribution report unchanged.

# Serialization

Versioned scope, Scoped post-free contribution cut, commitments and independent cash evidence, evidence cutoff and disjoint qualification status.

# Testing

**Proposed; NotRun.** USD100 commitment with USD60 confirmed and USD40 open; USD20 loan separate.
