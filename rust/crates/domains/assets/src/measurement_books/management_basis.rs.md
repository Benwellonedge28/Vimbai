<!-- Keep management projection separate; planned design only, no implementation claimed. -->

# Ownership

This file owns keep management projection separate for Scoped management basis, method and residual.

# Does not own

This file does not own payment execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Projection does not drive retirement or posting

# Integration

~~~text
Scoped Scoped management basis, method and residual
   ↓
Keep management projection separate
   ↓
Authorized management basis view
~~~

# Scalability

Use bounded pages and a scoped management basis index pinned to the requested cutoff.

# Determinism

Freeze exact identities, authority and source editions; preserve original operation semantics.

# Resource safety

Check current reader authorization and each evidence scope before dereferencing.

# Errors

EvidenceMissing or RevisionConflict retains original management basis unchanged.

# Serialization

Versioned scope, Scoped management basis, method and residual, provenance and disjoint qualification status.

# Testing

**Proposed; NotRun.** USD100 floor shown without lifecycle mutation.
