<!-- Reject mixed effective and reported views; planned design only, no implementation claimed. -->

# Ownership

This file owns reject mixed effective and reported views for OwnershipSnapshot and source edition.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

Never show new event under older recorded cut

# Integration

~~~text
Scoped OwnershipSnapshot and source edition
   ↓
Reject mixed effective and reported views
   ↓
Authorized temporal consistency review
~~~

# Scalability

Page indexed temporal consistency by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous temporal consistency and historical proof.

# Serialization

Versioned scope, OwnershipSnapshot and source edition, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Prior view unchanged after backdated correction.
