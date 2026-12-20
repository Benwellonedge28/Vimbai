<!-- Keep historical relationship data restricted; planned design only, no implementation claimed. -->

# Ownership

This file owns keep historical relationship data restricted for DonorCut, current grant and frozen relation refs.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

Loss of access doesn't delete approved aggregate history

# Integration

~~~text
Scoped DonorCut, current grant and frozen relation refs
   ↓
Keep historical relationship data restricted
   ↓
Authorized relationship history review
~~~

# Scalability

Page indexed relationship history by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous relationship history and historical proof.

# Serialization

Versioned scope, DonorCut, current grant and frozen relation refs, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Identity export denied after revocation.
