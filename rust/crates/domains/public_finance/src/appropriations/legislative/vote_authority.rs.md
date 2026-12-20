<!-- Vote ceiling and release; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for vote ceiling and release.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

retain exact operative vote edition and release as separate proof

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Vote ceiling and release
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

**Proposed; NotRun.** Approved vote100 with release60 does not admit70
