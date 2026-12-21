<!-- Check available balance against scoped eligibility; planned design only, no implementation claimed. -->

# Ownership

This file owns check available balance against scoped eligibility for FundCut, commitment receipts and intended programme.

# Does not own

This file does not own grant issuance, payouts, Accounting recognition or Ledger posting.

# Invariants

No approval of amount beyond qualified remaining binding

# Integration

~~~text
Scoped FundCut, commitment receipts and intended programme
   ↓
Check available balance against scoped eligibility
   ↓
Authorized eligibility review
~~~

# Scalability

Page indexed scoped eligibility records at one immutable evidence cut.

# Determinism

Freeze scoped identifiers and owner-issued editions; distinguish historical and current authority.

# Resource safety

Recheck current actor grant before accessing linked records; disclose only approved data.

# Errors

MissingEvidence or ScopeConflict leaves prior eligibility unchanged.

# Serialization

Versioned scope, FundCut, commitment receipts and intended programme, evidence cutoff and disjoint qualification status.

# Testing

**Proposed; NotRun.** USD100 less USD70 leaves USD30; USD40 cannot fully qualify.
