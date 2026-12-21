<!-- Same-basis invoice qualification; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for same-basis invoice qualification.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

do not compare nominal amounts across currencies; unresolved conversion when source missing

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Same-basis invoice qualification
   ↓
Authorized Procurement readers and qualification gate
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

**Proposed; NotRun.** USD25 vs USD22.50 actual gap2.50; foreign nominal equality not qualified
