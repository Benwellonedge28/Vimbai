<!-- Annual appropriation scope; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for annual appropriation scope.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

cross-year and institutional approval do not carry merely by matching role or amount

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Annual appropriation scope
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

**Proposed; NotRun.** A/F1 mandate doesn't authorize A later or B current
