<!-- Hierarchy is not delegation; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for hierarchy is not delegation.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

retain approved parent role link but require explicit authority for requested scope

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Hierarchy is not delegation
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

**Proposed; NotRun.** Known inherited role title in B cannot use A's mandate
