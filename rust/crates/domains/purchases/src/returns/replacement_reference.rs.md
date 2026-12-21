<!-- Replacement lineage independence; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for replacement lineage independence.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

replacement requires separately observed owner evidence and cannot be inferred from accepted return or credit

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Replacement lineage independence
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

**Proposed; NotRun.** Supplier received1 and credited1, no replacement or refund inferred
