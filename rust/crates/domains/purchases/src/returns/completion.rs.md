<!-- Return completion criteria; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for return completion criteria.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

distinguish complete supplier processing, any outstanding unit, and independently qualified financial result

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Return completion criteria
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

**Proposed; NotRun.** Two authorized, one accepted/credited and no refund => unresolved extent remains
