<!-- Verify scoped consent without releasing funds; planned design only, no implementation claimed. -->

# Ownership

This file owns verify scoped consent without releasing funds for ConsentId, affected restriction and grant edition.

# Does not own

This file does not own grant issuance, payouts, Accounting recognition or Ledger posting.

# Invariants

Consent is one evidence source, not execution authority

# Integration

~~~text
Scoped ConsentId, affected restriction and grant edition
   ↓
Verify scoped consent without releasing funds
   ↓
Authorized donor consent review
~~~

# Scalability

Page indexed scoped donor consent records at one immutable evidence cut.

# Determinism

Freeze scoped identifiers and owner-issued editions; distinguish historical and current authority.

# Resource safety

Recheck current actor grant before accessing linked records; disclose only approved data.

# Errors

MissingEvidence or ScopeConflict leaves prior donor consent unchanged.

# Serialization

Versioned scope, ConsentId, affected restriction and grant edition, evidence cutoff and disjoint qualification status.

# Testing

**Proposed; NotRun.** Old qualified signature under prior board does not admit current change.
