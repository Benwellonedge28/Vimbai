<!-- Derive qualified unpaid commitment by source; planned design only, no implementation claimed. -->

# Ownership

This file owns derive qualified unpaid commitment by source for CommitmentId, face amount and applied capital receipts.

# Does not own

This file does not own grant issuance, payouts, Accounting recognition or Ledger posting.

# Invariants

Do not apply unrelated cash to partnered capital

# Integration

~~~text
Scoped CommitmentId, face amount and applied capital receipts
   ↓
Derive qualified unpaid commitment by source
   ↓
Authorized outstanding commitments review
~~~

# Scalability

Page indexed scoped outstanding commitments records at one immutable evidence cut.

# Determinism

Freeze scoped identifiers and owner-issued editions; distinguish historical and current authority.

# Resource safety

Recheck current actor grant before accessing linked records; disclose only approved data.

# Errors

MissingEvidence or ScopeConflict leaves prior outstanding commitments unchanged.

# Serialization

Versioned scope, CommitmentId, face amount and applied capital receipts, evidence cutoff and disjoint qualification status.

# Testing

**Proposed; NotRun.** Only USD60 linked reduces USD100 commitment to USD40.
