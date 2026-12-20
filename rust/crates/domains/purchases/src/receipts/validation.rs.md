<!-- Exact receipt validation; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for exact receipt validation.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

validate scope, units and origination identity with physical versus accepted quantities separately

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Exact receipt validation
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

**Proposed; NotRun.** 10 received,9 accepted,1 held; identical replay does not increment
