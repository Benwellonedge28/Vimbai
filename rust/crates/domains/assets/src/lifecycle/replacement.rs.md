<!-- Link replaced asset without erasing lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns link replaced asset without erasing lineage for OldAssetId, successor ref and approved replacement evidence.

# Does not own

This file does not own cash execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Each record retains its original component identity and date

# Integration

~~~text
Scoped OldAssetId, successor ref and approved replacement evidence
   ↓
Link replaced asset without erasing lineage
   ↓
Authorized replacement view
~~~

# Scalability

Page scoped replacement with explicit budget and fixed evidence cutoff.

# Determinism

Freeze exact identifiers, owner versions and original digest before comparing evidence.

# Resource safety

Require current authorization to dereference scoped records; avoid foreign disclosures.

# Errors

EvidenceMissing or RevisionConflict preserves prior replacement and scoped history.

# Serialization

Versioned scope, OldAssetId, successor ref and approved replacement evidence, observation provenance and explicit outcome status.

# Testing

**Proposed; NotRun.** Equal-valued swapped predecessor does not qualify.
