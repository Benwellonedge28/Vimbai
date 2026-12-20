<!-- Cure time and proof coordinates; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for cure time and proof coordinates.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

governing deadline is separate from independent cure evidence and response standing

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Cure time and proof coordinates
   ↓
Authorized Contracts administrative readers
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

**Proposed; NotRun.** Within-window mitigation without cure remains unverified
