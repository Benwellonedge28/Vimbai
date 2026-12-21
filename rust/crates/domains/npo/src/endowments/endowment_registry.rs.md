<!-- Scope endowment records by original principal terms; planned design only, no implementation claimed. -->

# Ownership

This file owns scope endowment records by original principal terms for EndowmentKey, terms ref and evidence cut.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

Preserve prior terms on migration

# Integration

~~~text
Scoped EndowmentKey, terms ref and evidence cut
   ↓
Scope endowment records by original principal terms
   ↓
Authorized endowment registry review
~~~

# Scalability

Page indexed endowment registry by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous endowment registry and historical proof.

# Serialization

Versioned scope, EndowmentKey, terms ref and evidence cut, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Changed restriction blocks adoption.
