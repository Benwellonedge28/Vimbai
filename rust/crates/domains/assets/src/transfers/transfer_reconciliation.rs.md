<!-- Reconcile transfer evidence exactly; planned design only, no implementation claimed. -->

# Ownership

This file owns reconcile transfer evidence exactly for OriginRegisterCut, destination and stable ComponentIds.

# Does not own

This file does not own payment execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Identical totals cannot substitute original edge proof

# Integration

~~~text
Scoped OriginRegisterCut, destination and stable ComponentIds
   ↓
Reconcile transfer evidence exactly
   ↓
Authorized transfer reconciliation view
~~~

# Scalability

Use bounded pages and a scoped transfer reconciliation index pinned to the requested cutoff.

# Determinism

Freeze exact identities, authority and source editions; preserve original operation semantics.

# Resource safety

Check current reader authorization and each evidence scope before dereferencing.

# Errors

EvidenceMissing or RevisionConflict retains original transfer reconciliation unchanged.

# Serialization

Versioned scope, OriginRegisterCut, destination and stable ComponentIds, provenance and disjoint qualification status.

# Testing

**Proposed; NotRun.** Swapped equal-cost component IDs fail reconciliation.
