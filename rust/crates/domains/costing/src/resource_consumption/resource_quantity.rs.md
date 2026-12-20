<!-- Resource physical versus equivalent quantities; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for resource physical versus equivalent quantities.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

retain independently measured physical quantities distinct from analytical equivalent units

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Resource physical versus equivalent quantities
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

**Proposed; NotRun.** 2 WIP physical remains2 while equivalent contribution=1
