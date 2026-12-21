<!-- Represent administrative held-for-sale status; planned design only, no implementation claimed. -->

# Ownership

This file owns represent administrative held-for-sale status for AssetId, qualified decision and effective cut.

# Does not own

This file does not own payment execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Classification does not authorize sale or derecognition

# Integration

~~~text
Scoped AssetId, qualified decision and effective cut
   ↓
Represent administrative held-for-sale status
   ↓
Authorized classification view
~~~

# Scalability

Use bounded pages and a scoped classification index pinned to the requested cutoff.

# Determinism

Freeze exact identities, authority and source editions; preserve original operation semantics.

# Resource safety

Check current reader authorization and each evidence scope before dereferencing.

# Errors

EvidenceMissing or RevisionConflict retains original classification unchanged.

# Serialization

Versioned scope, AssetId, qualified decision and effective cut, provenance and disjoint qualification status.

# Testing

**Proposed; NotRun.** Retirement with quote stays financially unresolved.
