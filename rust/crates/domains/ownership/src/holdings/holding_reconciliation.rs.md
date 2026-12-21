<!-- Compare holdings by identity and basis; planned design only, no implementation claimed. -->

# Ownership

This file owns compare holdings by identity and basis for OriginalIssuerCut and holder map.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

Counts can't justify wrong issuer/class links

# Integration

~~~text
Scoped OriginalIssuerCut and holder map
   ↓
Compare holdings by identity and basis
   ↓
Authorized holding reconciliation review
~~~

# Scalability

Page indexed holding reconciliation by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous holding reconciliation and historical proof.

# Serialization

Versioned scope, OriginalIssuerCut and holder map, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Imported class mapped to wrong issuer blocks cutover.
