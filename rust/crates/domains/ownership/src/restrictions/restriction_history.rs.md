<!-- Retain restriction acts linked to qualified units; planned design only, no implementation claimed. -->

# Ownership

This file owns retain restriction acts linked to qualified units for RestrictionId, exact units and origin cut.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

No extension to unassigned balance

# Integration

~~~text
Scoped RestrictionId, exact units and origin cut
   ↓
Retain restriction acts linked to qualified units
   ↓
Authorized restriction history review
~~~

# Scalability

Page indexed restriction history by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous restriction history and historical proof.

# Serialization

Versioned scope, RestrictionId, exact units and origin cut, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Ten inherited units retain only their independently approved restriction.
