<!-- Verify partner mapping per row; planned design only, no implementation claimed. -->

# Ownership

This file owns verify partner mapping per row for RegisterCut, stable PartnerId and owner contribution evidence.

# Does not own

This file does not own grant issuance, payouts, Accounting recognition or Ledger posting.

# Invariants

Equal totals cannot hide changed holder

# Integration

~~~text
Scoped RegisterCut, stable PartnerId and owner contribution evidence
   ↓
Verify partner mapping per row
   ↓
Authorized partner register review
~~~

# Scalability

Page indexed scoped partner register records at one immutable evidence cut.

# Determinism

Freeze scoped identifiers and owner-issued editions; distinguish historical and current authority.

# Resource safety

Recheck current actor grant before accessing linked records; disclose only approved data.

# Errors

MissingEvidence or ScopeConflict leaves prior partner register unchanged.

# Serialization

Versioned scope, RegisterCut, stable PartnerId and owner contribution evidence, evidence cutoff and disjoint qualification status.

# Testing

**Proposed; NotRun.** Mapping changed to another partner blocks cutover.
