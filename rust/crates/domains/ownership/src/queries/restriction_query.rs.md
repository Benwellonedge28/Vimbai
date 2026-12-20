<!-- Read exact scope of inherited restriction; planned design only, no implementation claimed. -->

# Ownership

This file owns read exact scope of inherited restriction for RestrictionCut, inheritance proof and amount units.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

Do not extrapolate across whole pool

# Integration

~~~text
Scoped RestrictionCut, inheritance proof and amount units
   ↓
Read exact scope of inherited restriction
   ↓
Authorized restriction query review
~~~

# Scalability

Page indexed restriction query by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous restriction query and historical proof.

# Serialization

Versioned scope, RestrictionCut, inheritance proof and amount units, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Ten qualified units restricted, unassigned fifteen remain separate.
