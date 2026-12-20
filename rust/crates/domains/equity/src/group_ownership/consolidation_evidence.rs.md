<!-- Compare parent and holder identities exactly; planned design only, no implementation claimed. -->

# Ownership

This file owns compare parent and holder identities exactly for EntityGroupCut and original edge map.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

Equal share totals do not certify reconciliation

# Integration

~~~text
Scoped EntityGroupCut and original edge map
   ↓
Compare parent and holder identities exactly
   ↓
Authorized consolidation evidence review
~~~

# Scalability

Page indexed consolidation evidence by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous consolidation evidence and historical proof.

# Serialization

Versioned scope, EntityGroupCut and original edge map, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Changed holder association prevents cutover.
