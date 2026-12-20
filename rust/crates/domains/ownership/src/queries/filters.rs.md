<!-- Filter only after checking current scoped viewer; planned design only, no implementation claimed. -->

# Ownership

This file owns filter only after checking current scoped viewer for BookScope, authorized graph and filter keys.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

Name filters never widen issuer scope

# Integration

~~~text
Scoped BookScope, authorized graph and filter keys
   ↓
Filter only after checking current scoped viewer
   ↓
Authorized filters review
~~~

# Scalability

Page indexed filters by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous filters and historical proof.

# Serialization

Versioned scope, BookScope, authorized graph and filter keys, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Local holder does not see foreign maker.
