<!-- Quantity basis and valuation separation; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for quantity basis and valuation separation.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

compare actual physical consumption to like unit basis and never replace stock counts by equivalent units

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Quantity basis and valuation separation
   ↓
Authorized Costing administrative readers
~~~

# Scalability

Page matching scoped evidence against fixed authorized cut; report incomplete reads.

# Determinism

Pin source identity, dimensions, effective time and applicable policy edition.

# Resource safety

Keep prior evidence immutable on conflict or cancellation, with no inferred external effect.

# Errors

WrongScope, BasisMismatch, EvidenceMissing or ReplayConflict as applicable.

# Serialization

Versioned scoped identities, exact supplied values and explicit evidence status.

# Testing

**Proposed; NotRun.** 2 WIP contributes1 equivalent but remains2 measured units
