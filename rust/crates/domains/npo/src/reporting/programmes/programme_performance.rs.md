<!-- Keep missing and zero performance separate; planned design only, no implementation claimed. -->

# Ownership

This file owns keep missing and zero performance separate for ProgrammeCut, qualified observations and availability status.

# Does not own

This file does not own grant issuance, payouts, Accounting recognition or Ledger posting.

# Invariants

Missing observations never generate a success result

# Integration

~~~text
Scoped ProgrammeCut, qualified observations and availability status
   ↓
Keep missing and zero performance separate
   ↓
Authorized programme performance review
~~~

# Scalability

Page indexed scoped programme performance records at one immutable evidence cut.

# Determinism

Freeze scoped identifiers and owner-issued editions; distinguish historical and current authority.

# Resource safety

Recheck current actor grant before accessing linked records; disclose only approved data.

# Errors

MissingEvidence or ScopeConflict leaves prior programme performance unchanged.

# Serialization

Versioned scope, ProgrammeCut, qualified observations and availability status, evidence cutoff and disjoint qualification status.

# Testing

**Proposed; NotRun.** Report approved yet empty sample remains unknown.
