<!-- Read historical position by stable asset key; planned design only, no implementation claimed. -->

# Ownership

This file owns read historical position by stable asset key for AssetId, reviewer scope and recorded cutoff.

# Does not own

This file does not own payment execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Serial alias cannot resolve a distinct owned or leased position automatically

# Integration

~~~text
Scoped AssetId, reviewer scope and recorded cutoff
   ↓
Read historical position by stable asset key
   ↓
Authorized historical query view
~~~

# Scalability

Use bounded pages and a scoped historical query index pinned to the requested cutoff.

# Determinism

Freeze exact identities, authority and source editions; preserve original operation semantics.

# Resource safety

Check current reader authorization and each evidence scope before dereferencing.

# Errors

EvidenceMissing or RevisionConflict retains original historical query unchanged.

# Serialization

Versioned scope, AssetId, reviewer scope and recorded cutoff, provenance and disjoint qualification status.

# Testing

**Proposed; NotRun.** Both same-serial records independently queryable.
