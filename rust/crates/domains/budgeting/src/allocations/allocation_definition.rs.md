<!-- Allocation-policy definition; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for allocation-policy definition.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

store basis types and zero-basis handling openly; reject unspecified precision or recipient order

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Allocation-policy definition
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

**Proposed; NotRun.** Equal weights at2dp return 33.34/33.34/33.33
