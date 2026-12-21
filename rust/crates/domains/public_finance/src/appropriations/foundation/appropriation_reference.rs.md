<!-- Authority identity versus allotment; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for authority identity versus allotment.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

reserve reference to original appropriation revision and distinguish released slice

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Authority identity versus allotment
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

**Proposed; NotRun.** Authority100 and released60 kept distinct in admission
