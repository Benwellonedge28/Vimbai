<!-- Document versioned voting terms without authority mutation; planned design only, no implementation claimed. -->

# Ownership

This file owns document versioned voting terms without authority mutation for AgreementEdition and scoped rights source.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

Agreement not confirmed share registration

# Integration

~~~text
Scoped AgreementEdition and scoped rights source
   ↓
Document versioned voting terms without authority mutation
   ↓
Authorized voting terms review
~~~

# Scalability

Page indexed voting terms by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous voting terms and historical proof.

# Serialization

Versioned scope, AgreementEdition and scoped rights source, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Draft holding does not become verified vote.
