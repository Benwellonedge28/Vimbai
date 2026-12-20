<!-- Derive eligible vote percentage only at qualified cut; planned design only, no implementation claimed. -->

# Ownership

This file owns derive eligible vote percentage only at qualified cut for HolderRegisterCut and scoped voter terms.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

Do not grant access or votes from draft shares

# Integration

~~~text
Scoped HolderRegisterCut and scoped voter terms
   ↓
Derive eligible vote percentage only at qualified cut
   ↓
Authorized voting percentage review
~~~

# Scalability

Page indexed voting percentage by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous voting percentage and historical proof.

# Serialization

Versioned scope, HolderRegisterCut and scoped voter terms, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Unconfirmed holder contributes no eligible units.
