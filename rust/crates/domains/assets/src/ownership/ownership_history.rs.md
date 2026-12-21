<!-- Read ownership and rights at frozen cut; planned design only, no implementation claimed. -->

# Ownership

This file owns read ownership and rights at frozen cut for AssetId, recorded cut and title/use references.

# Does not own

This file does not own payment execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Same serial cannot merge leased and owned history

# Integration

~~~text
Scoped AssetId, recorded cut and title/use references
   ↓
Read ownership and rights at frozen cut
   ↓
Authorized ownership history view
~~~

# Scalability

Use bounded pages and a scoped ownership history index pinned to the requested cutoff.

# Determinism

Freeze exact identities, authority and source editions; preserve original operation semantics.

# Resource safety

Check current reader authorization and each evidence scope before dereferencing.

# Errors

EvidenceMissing or RevisionConflict retains original ownership history unchanged.

# Serialization

Versioned scope, AssetId, recorded cut and title/use references, provenance and disjoint qualification status.

# Testing

**Proposed; NotRun.** Both same-serial records preserve distinct rights.
