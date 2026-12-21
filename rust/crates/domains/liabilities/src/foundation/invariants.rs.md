<!-- Conserve obligation identities through revisions; planned design only, no implementation claimed. -->

# Ownership

This file owns conserve obligation identities through revisions for Scoped contract cut, exact obligation IDs and evidence states.

# Does not own

This file does not own cash execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Total equivalence cannot hide records or infer recognition

# Integration

~~~text
Scoped Scoped contract cut, exact obligation IDs and evidence states
   ↓
Conserve obligation identities through revisions
   ↓
Authorized invariants view
~~~

# Scalability

Page scoped invariants with explicit budget and fixed evidence cutoff.

# Determinism

Freeze exact identifiers, owner versions and original digest before comparing evidence.

# Resource safety

Require current authorization to dereference scoped records; avoid foreign disclosures.

# Errors

EvidenceMissing or RevisionConflict preserves prior invariants and scoped history.

# Serialization

Versioned scope, Scoped contract cut, exact obligation IDs and evidence states, observation provenance and explicit outcome status.

# Testing

**Proposed; NotRun.** C2 retains distinct USD100 and USD50 obligations after retry.
