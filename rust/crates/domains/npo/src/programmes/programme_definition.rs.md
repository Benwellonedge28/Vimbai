<!-- Record approved programme description and measurement scope; planned design only, no implementation claimed. -->

# Ownership

This file owns record approved programme description and measurement scope for ProgrammeEdition and observation availability.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

Definition and target not impact fact

# Integration

~~~text
Scoped ProgrammeEdition and observation availability
   ↓
Record approved programme description and measurement scope
   ↓
Authorized programme definition review
~~~

# Scalability

Page indexed programme definition by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous programme definition and historical proof.

# Serialization

Versioned scope, ProgrammeEdition and observation availability, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** No actual observations yields unknown not zero.
