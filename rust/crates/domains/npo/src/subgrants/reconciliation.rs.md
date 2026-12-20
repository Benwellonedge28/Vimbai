<!-- Check distinct subgrant scopes and parent evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns check distinct subgrant scopes and parent evidence for SubgrantCut, ParentGrantId and source restriction map.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

No programme offset under wrong scope

# Integration

~~~text
Scoped SubgrantCut, ParentGrantId and source restriction map
   ↓
Check distinct subgrant scopes and parent evidence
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

Versioned scope, SubgrantCut, ParentGrantId and source restriction map, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Same count with restriction swapped refuses cutover.
