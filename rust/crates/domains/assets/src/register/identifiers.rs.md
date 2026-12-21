<!-- Retain immutable asset and component keys; planned design only, no implementation claimed. -->

# Ownership

This file owns retain immutable asset and component keys for AssetId, ComponentId and source mapping.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

Never join equal-value components by amount alone

# Integration

~~~text
Scoped AssetId, ComponentId and source mapping
   ↓
Retain immutable asset and component keys
   ↓
Authorized identifiers view
~~~

# Scalability

Index scoped identifiers and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous identifiers unchanged.

# Serialization

Versioned scope, AssetId, ComponentId and source mapping, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** Swap of two equal-cost component links fails persisted mapping check.
