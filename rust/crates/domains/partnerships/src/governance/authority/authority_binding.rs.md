<!-- Bind operating authority and evidence without grants; planned design only, no implementation claimed. -->

# Ownership

This file owns bind operating authority and evidence without grants for AuthorityRef, PartnershipId and role context.

# Does not own

This file does not own grant issuance, payouts, Accounting recognition or Ledger posting.

# Invariants

Recording evidence does not create access grant

# Integration

~~~text
Scoped AuthorityRef, PartnershipId and role context
   ↓
Bind operating authority and evidence without grants
   ↓
Authorized authority binding review
~~~

# Scalability

Page indexed scoped authority binding records at one immutable evidence cut.

# Determinism

Freeze scoped identifiers and owner-issued editions; distinguish historical and current authority.

# Resource safety

Recheck current actor grant before accessing linked records; disclose only approved data.

# Errors

MissingEvidence or ScopeConflict leaves prior authority binding unchanged.

# Serialization

Versioned scope, AuthorityRef, PartnershipId and role context, evidence cutoff and disjoint qualification status.

# Testing

**Proposed; NotRun.** Unauthorised partner remains blocked from Book.
