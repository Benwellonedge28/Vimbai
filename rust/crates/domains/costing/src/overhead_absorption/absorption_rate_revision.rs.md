<!-- Historical rate version; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for historical rate version.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

retain past standard edition, changing future rate never rewrites past comparison

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Historical rate version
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

**Proposed; NotRun.** 7 units ×(12−10)=14 adverse remains after next standard
