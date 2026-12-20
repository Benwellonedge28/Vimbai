<!-- Preserve exact component and asset association; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve exact component and asset association for AssetEvidence, ComponentRef and source revision.

# Does not own

This file does not own payment execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Same amount does not permit swapping component evidence

# Integration

~~~text
Scoped AssetEvidence, ComponentRef and source revision
   ↓
Preserve exact component and asset association
   ↓
Authorized provenance view
~~~

# Scalability

Use bounded pages and a scoped provenance index pinned to the requested cutoff.

# Determinism

Freeze exact identities, authority and source editions; preserve original operation semantics.

# Resource safety

Check current reader authorization and each evidence scope before dereferencing.

# Errors

EvidenceMissing or RevisionConflict retains original provenance unchanged.

# Serialization

Versioned scope, AssetEvidence, ComponentRef and source revision, provenance and disjoint qualification status.

# Testing

**Proposed; NotRun.** Migration rollup with wrong link is blocked.
