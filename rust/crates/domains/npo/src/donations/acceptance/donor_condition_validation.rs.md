<!-- Verify donor condition without allocating money; planned design only, no implementation claimed. -->

# Ownership

This file owns verify donor condition without allocating money for DonorTerms, ProgrammeScope and authority cut.

# Does not own

This file does not own grant issuance, payouts, Accounting recognition or Ledger posting.

# Invariants

Absent or mismatched condition leaves eligibility unresolved

# Integration

~~~text
Scoped DonorTerms, ProgrammeScope and authority cut
   ↓
Verify donor condition without allocating money
   ↓
Authorized donor condition validation review
~~~

# Scalability

Page indexed scoped donor condition validation records at one immutable evidence cut.

# Determinism

Freeze scoped identifiers and owner-issued editions; distinguish historical and current authority.

# Resource safety

Recheck current actor grant before accessing linked records; disclose only approved data.

# Errors

MissingEvidence or ScopeConflict leaves prior donor condition validation unchanged.

# Serialization

Versioned scope, DonorTerms, ProgrammeScope and authority cut, evidence cutoff and disjoint qualification status.

# Testing

**Proposed; NotRun.** Request for B cannot use donor terms naming A.
