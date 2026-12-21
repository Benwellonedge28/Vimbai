<!-- Select historical effective and recorded cuts; planned design only, no implementation claimed. -->

# Ownership

This file owns select historical effective and recorded cuts for ReportingPeriod, active terms edition and owner cutoff.

# Does not own

This file does not own grant issuance, payouts, Accounting recognition or Ledger posting.

# Invariants

A proposed date does not update earlier financial position

# Integration

~~~text
Scoped ReportingPeriod, active terms edition and owner cutoff
   ↓
Select historical effective and recorded cuts
   ↓
Authorized reporting period review
~~~

# Scalability

Page indexed scoped reporting period records at one immutable evidence cut.

# Determinism

Freeze scoped identifiers and owner-issued editions; distinguish historical and current authority.

# Resource safety

Recheck current actor grant before accessing linked records; disclose only approved data.

# Errors

MissingEvidence or ScopeConflict leaves prior reporting period unchanged.

# Serialization

Versioned scope, ReportingPeriod, active terms edition and owner cutoff, evidence cutoff and disjoint qualification status.

# Testing

**Proposed; NotRun.** June and July prior ownership are reproducible.
