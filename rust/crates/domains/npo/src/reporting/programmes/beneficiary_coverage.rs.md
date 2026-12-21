<!-- Report named counts independently and redact identities; planned design only, no implementation claimed. -->

# Ownership

This file owns report named counts independently and redact identities for ProgrammeId, target, register, delivery evidence and grant cut.

# Does not own

This file does not own grant issuance, payouts, Accounting recognition or Ledger posting.

# Invariants

No disclosure after revocation and no projected count cast as delivered

# Integration

~~~text
Scoped ProgrammeId, target, register, delivery evidence and grant cut
   ↓
Report named counts independently and redact identities
   ↓
Authorized beneficiary coverage review
~~~

# Scalability

Page indexed scoped beneficiary coverage records at one immutable evidence cut.

# Determinism

Freeze scoped identifiers and owner-issued editions; distinguish historical and current authority.

# Resource safety

Recheck current actor grant before accessing linked records; disclose only approved data.

# Errors

MissingEvidence or ScopeConflict leaves prior beneficiary coverage unchanged.

# Serialization

Versioned scope, ProgrammeId, target, register, delivery evidence and grant cut, evidence cutoff and disjoint qualification status.

# Testing

**Proposed; NotRun.** 100 targeted, 70 registered and 50 delivered preserve distinct measures.
