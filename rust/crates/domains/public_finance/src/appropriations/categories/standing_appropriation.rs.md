<!-- Standing evidence applicability; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for standing evidence applicability.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

standing record requirements must match current institution and operative interval

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Standing evidence applicability
   ↓
Authorized Public_Finance administrative readers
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

**Proposed; NotRun.** Expired mandatary cannot approve under a nominally standing authorization
