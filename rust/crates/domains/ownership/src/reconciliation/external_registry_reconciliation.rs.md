<!-- Check exact external issuer identifiers; planned design only, no implementation claimed. -->

# Ownership

This file owns check exact external issuer identifiers for Source registry keys and target canonical issuer/class.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

Do not reconcile on raw totals or names

# Integration

~~~text
Scoped Source registry keys and target canonical issuer/class
   ↓
Check exact external issuer identifiers
   ↓
Authorized external registry reconciliation review
~~~

# Scalability

Page indexed external registry reconciliation by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous external registry reconciliation and historical proof.

# Serialization

Versioned scope, Source registry keys and target canonical issuer/class, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Class moved to wrong issuer blocks publication.
