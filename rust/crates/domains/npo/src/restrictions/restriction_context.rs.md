<!-- Resolve fund eligibility at owner cut; planned design only, no implementation claimed. -->

# Ownership

This file owns resolve fund eligibility at owner cut for BookId, PurposeRef and restricted fund cut.

# Does not own

This file does not own grant issuance, payouts, Accounting recognition or Ledger posting.

# Invariants

Eligibility only within defined programme context

# Integration

~~~text
Scoped BookId, PurposeRef and restricted fund cut
   ↓
Resolve fund eligibility at owner cut
   ↓
Authorized restriction context review
~~~

# Scalability

Page indexed scoped restriction context records at one immutable evidence cut.

# Determinism

Freeze scoped identifiers and owner-issued editions; distinguish historical and current authority.

# Resource safety

Recheck current actor grant before accessing linked records; disclose only approved data.

# Errors

MissingEvidence or ScopeConflict leaves prior restriction context unchanged.

# Serialization

Versioned scope, BookId, PurposeRef and restricted fund cut, evidence cutoff and disjoint qualification status.

# Testing

**Proposed; NotRun.** Amount available for A never becomes B availability.
