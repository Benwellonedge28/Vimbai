<!-- Reference documentation against exact disclosure scope; planned design only, no implementation claimed. -->

# Ownership

This file owns reference documentation against exact disclosure scope for ArtifactId, actor scope and publication grant.

# Does not own

This file does not own grant issuance, payouts, Accounting recognition or Ledger posting.

# Invariants

Attach does not confer release authority

# Integration

~~~text
Scoped ArtifactId, actor scope and publication grant
   ↓
Reference documentation against exact disclosure scope
   ↓
Authorized supporting evidence review
~~~

# Scalability

Page indexed scoped supporting evidence records at one immutable evidence cut.

# Determinism

Freeze scoped identifiers and owner-issued editions; distinguish historical and current authority.

# Resource safety

Recheck current actor grant before accessing linked records; disclose only approved data.

# Errors

MissingEvidence or ScopeConflict leaves prior supporting evidence unchanged.

# Serialization

Versioned scope, ArtifactId, actor scope and publication grant, evidence cutoff and disjoint qualification status.

# Testing

**Proposed; NotRun.** Revoked audience receives no document metadata.
