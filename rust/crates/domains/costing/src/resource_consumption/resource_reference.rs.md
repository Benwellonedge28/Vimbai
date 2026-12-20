<!-- Measured resource identity; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for measured resource identity.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

pin resource and compatible measured units, demand separate from capacity

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Measured resource identity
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

**Proposed; NotRun.** Requested12 machine-hours vs verified availability10 yields gap2
