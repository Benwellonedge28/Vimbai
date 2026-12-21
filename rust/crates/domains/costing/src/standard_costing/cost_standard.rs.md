<!-- Standard-cut exact basis; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for standard-cut exact basis.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

freeze exact cost standard version and units for historical actual comparison

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Standard-cut exact basis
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

**Proposed; NotRun.** 7 units actual12 standard10 gives14 adverse, not next-period figure
