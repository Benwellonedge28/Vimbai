<!-- Read cash and unit evidence separately; planned design only, no implementation claimed. -->

# Ownership

This file owns read cash and unit evidence separately for OwnerCapitalRef, register proof and cash status.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

Do not increase unit count on receipt replay

# Integration

~~~text
Scoped OwnerCapitalRef, register proof and cash status
   ↓
Read cash and unit evidence separately
   ↓
Authorized reconciliation review
~~~

# Scalability

Page indexed reconciliation by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous reconciliation and historical proof.

# Serialization

Versioned scope, OwnerCapitalRef, register proof and cash status, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** 60 issued after qualified register; unissued40.
