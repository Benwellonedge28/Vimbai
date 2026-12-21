<!-- Bind restriction to programme purpose; planned design only, no implementation claimed. -->

# Ownership

This file owns bind restriction to programme purpose for FundRef, ProgrammeRef and exact scope.

# Does not own

This file does not own grant issuance, payouts, Accounting recognition or Ledger posting.

# Invariants

Scope mismatch remains ineligible; no unrestricted fallback

# Integration

~~~text
Scoped FundRef, ProgrammeRef and exact scope
   ↓
Bind restriction to programme purpose
   ↓
Authorized restriction definition review
~~~

# Scalability

Page indexed scoped restriction definition records at one immutable evidence cut.

# Determinism

Freeze scoped identifiers and owner-issued editions; distinguish historical and current authority.

# Resource safety

Recheck current actor grant before accessing linked records; disclose only approved data.

# Errors

MissingEvidence or ScopeConflict leaves prior restriction definition unchanged.

# Serialization

Versioned scope, FundRef, ProgrammeRef and exact scope, evidence cutoff and disjoint qualification status.

# Testing

**Proposed; NotRun.** Programme B cannot use funds restricted to programme A.
