<!-- Retain scoped component structure; planned design only, no implementation claimed. -->

# Ownership

This file owns retain scoped component structure for ParentAssetId, named part IDs and source map revision.

# Does not own

This file does not own cash execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Never merge same-price part records by value

# Integration

~~~text
Scoped ParentAssetId, named part IDs and source map revision
   ↓
Retain scoped component structure
   ↓
Authorized decomposition view
~~~

# Scalability

Page scoped decomposition with explicit budget and fixed evidence cutoff.

# Determinism

Freeze exact identifiers, owner versions and original digest before comparing evidence.

# Resource safety

Require current authorization to dereference scoped records; avoid foreign disclosures.

# Errors

EvidenceMissing or RevisionConflict preserves prior decomposition and scoped history.

# Serialization

Versioned scope, ParentAssetId, named part IDs and source map revision, observation provenance and explicit outcome status.

# Testing

**Proposed; NotRun.** Two equal-cost IDs remain bound to original parent position.
