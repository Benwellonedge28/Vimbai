<!-- Freeze exact loss allocation terms and residual ordering; planned design only, no implementation claimed. -->

# Ownership

This file owns freeze exact loss allocation terms and residual ordering for RatioEdition, scoped partners and deterministic residue rule.

# Does not own

This file does not own grant issuance, payouts, Accounting recognition or Ledger posting.

# Invariants

Row order never decides residual allocation

# Integration

~~~text
Scoped RatioEdition, scoped partners and deterministic residue rule
   ↓
Freeze exact loss allocation terms and residual ordering
   ↓
Authorized loss sharing review
~~~

# Scalability

Page indexed scoped loss sharing records at one immutable evidence cut.

# Determinism

Freeze scoped identifiers and owner-issued editions; distinguish historical and current authority.

# Resource safety

Recheck current actor grant before accessing linked records; disclose only approved data.

# Errors

MissingEvidence or ScopeConflict leaves prior loss sharing unchanged.

# Serialization

Versioned scope, RatioEdition, scoped partners and deterministic residue rule, evidence cutoff and disjoint qualification status.

# Testing

**Proposed; NotRun.** USD100.01 party list reorder yields stable same result.
