<!-- Preserve subscribed contractual terms without cash inference; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve subscribed contractual terms without cash inference for ContractRef, issued units and subscription price.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

Neither registered unit nor price proves payment

# Integration

~~~text
Scoped ContractRef, issued units and subscription price
   ↓
Preserve subscribed contractual terms without cash inference
   ↓
Authorized contract evidence review
~~~

# Scalability

Page indexed contract evidence by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous contract evidence and historical proof.

# Serialization

Versioned scope, ContractRef, issued units and subscription price, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** 20 subscription validated independent of12 cash.
