<!-- Resolve scoped condition precedence explicitly; planned design only, no implementation claimed. -->

# Ownership

This file owns resolve scoped condition precedence explicitly for CompetingRestrictionRefs and governing edition.

# Does not own

This file does not own grant issuance, payouts, Accounting recognition or Ledger posting.

# Invariants

Uncertain precedence blocks rather than relaxing restricted use

# Integration

~~~text
Scoped CompetingRestrictionRefs and governing edition
   ↓
Resolve scoped condition precedence explicitly
   ↓
Authorized restriction precedence review
~~~

# Scalability

Page indexed scoped restriction precedence records at one immutable evidence cut.

# Determinism

Freeze scoped identifiers and owner-issued editions; distinguish historical and current authority.

# Resource safety

Recheck current actor grant before accessing linked records; disclose only approved data.

# Errors

MissingEvidence or ScopeConflict leaves prior restriction precedence unchanged.

# Serialization

Versioned scope, CompetingRestrictionRefs and governing edition, evidence cutoff and disjoint qualification status.

# Testing

**Proposed; NotRun.** B cannot consume A funds despite broader generic condition.
