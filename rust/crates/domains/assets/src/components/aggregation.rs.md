<!-- Reconcile aggregate with component edge map; planned design only, no implementation claimed. -->

# Ownership

This file owns reconcile aggregate with component edge map for ParentAssetId, scoped component map and exact amounts.

# Does not own

This file does not own cash execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Equal aggregate not sufficient unless all mappings qualify

# Integration

~~~text
Scoped ParentAssetId, scoped component map and exact amounts
   ↓
Reconcile aggregate with component edge map
   ↓
Authorized aggregation view
~~~

# Scalability

Page scoped aggregation with explicit budget and fixed evidence cutoff.

# Determinism

Freeze exact identifiers, owner versions and original digest before comparing evidence.

# Resource safety

Require current authorization to dereference scoped records; avoid foreign disclosures.

# Errors

EvidenceMissing or RevisionConflict preserves prior aggregation and scoped history.

# Serialization

Versioned scope, ParentAssetId, scoped component map and exact amounts, observation provenance and explicit outcome status.

# Testing

**Proposed; NotRun.** Swapped equal-cost parts fail aggregate certification.
