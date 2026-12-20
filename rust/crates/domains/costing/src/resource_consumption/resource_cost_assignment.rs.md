<!-- Single-source eligible allocation; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for single-source eligible allocation.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

consuming eligible portion requires owner scope/identity proof; competing method cannot consume twice

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Single-source eligible allocation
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

**Proposed; NotRun.** 120 at3/1 gives90/30; another method gets AttributionConflict
