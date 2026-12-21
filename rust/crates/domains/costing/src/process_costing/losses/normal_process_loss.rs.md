<!-- Normal loss evidence basis; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for normal loss evidence basis.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

classify expected loss only under approved measured reconciliation and policy edition; no implied write-off

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Normal loss evidence basis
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

**Proposed; NotRun.** 10 physical input,7 complete,2 WIP,1 independently evidenced loss
