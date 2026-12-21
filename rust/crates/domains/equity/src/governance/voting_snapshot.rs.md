<!-- Freeze eligible participant map at cutoff; planned design only, no implementation claimed. -->

# Ownership

This file owns freeze eligible participant map at cutoff for VoteCut, holder IDs and class quantities.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

Matched total weight cannot hide changed holders

# Integration

~~~text
Scoped VoteCut, holder IDs and class quantities
   ↓
Freeze eligible participant map at cutoff
   ↓
Authorized voting snapshot review
~~~

# Scalability

Page indexed voting snapshot by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous voting snapshot and historical proof.

# Serialization

Versioned scope, VoteCut, holder IDs and class quantities, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Swapped positions block migration.
