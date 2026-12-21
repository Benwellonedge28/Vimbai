<!-- Keep same lineage under paged migration compare; planned design only, no implementation claimed. -->

# Ownership

This file owns keep same lineage under paged migration compare for StableCursor, SnapshotCut and scoped keys.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

Equal row counts cannot certify rows switched between pages

# Integration

~~~text
Scoped StableCursor, SnapshotCut and scoped keys
   ↓
Keep same lineage under paged migration compare
   ↓
Authorized pagination review
~~~

# Scalability

Page indexed pagination by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous pagination and historical proof.

# Serialization

Versioned scope, StableCursor, SnapshotCut and scoped keys, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Wrong issuer mapping surfaced at exact row.
