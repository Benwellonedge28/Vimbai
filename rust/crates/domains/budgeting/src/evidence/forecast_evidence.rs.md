<!-- Point and interval witness; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for point and interval witness.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

persist assumption provenance and separate confidence status, reject cyclic dependency nodes before inference

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Point and interval witness
   ↓
Authorized Budgeting administrative readers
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

**Proposed; NotRun.** USD100 point, unavailable interval, cyclic scenario blocked
