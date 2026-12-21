<!-- Read eligible votes without granting rights; planned design only, no implementation claimed. -->

# Ownership

This file owns read eligible votes without granting rights for QualifiedStakeCut and recorded vote criteria.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

Book access unrelated to entitlement preview

# Integration

~~~text
Scoped QualifiedStakeCut and recorded vote criteria
   ↓
Read eligible votes without granting rights
   ↓
Authorized voting entitlement review
~~~

# Scalability

Page indexed voting entitlement by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous voting entitlement and historical proof.

# Serialization

Versioned scope, QualifiedStakeCut and recorded vote criteria, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Draft assignment cannot add confirmed votes.
