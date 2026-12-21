<!-- Original return provenance; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for original return provenance.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

reference exact originating receipt, accepted lot and Book before allocating return quantity

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Original return provenance
   ↓
Authorized Purchases readers and qualification gate
~~~

# Scalability

Page matching scoped evidence against fixed authorized cut; report incomplete reads.

# Determinism

Pin exact source identity, scope, effective cut and policy revision.

# Resource safety

Keep prior evidence immutable on conflict or cancellation with no inferred external effect.

# Errors

WrongScope, BasisMismatch, EvidenceMissing or ReplayConflict as applicable.

# Serialization

Versioned scoped references, exact supplied values and explicit evidence status.

# Testing

**Proposed; NotRun.** 2 of9 accepted eligible; replay retains original without doubling
