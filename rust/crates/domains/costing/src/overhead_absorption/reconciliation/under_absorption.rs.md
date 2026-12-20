<!-- Applied shortfall witness; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for applied shortfall witness.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

derive only with measured amount and approved comparable overhead source

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Applied shortfall witness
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

**Proposed; NotRun.** Full verified84000 applied to84000 yields no shortfall; zero hours unresolved rate
