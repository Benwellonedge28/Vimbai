<!-- Stable award decision receipt; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for stable award decision receipt.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

qualify award revision with atomic owner effect and original operation identity

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Stable award decision receipt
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

**Proposed; NotRun.** Lost approval ACK resolves one award, no duplicates from competing request
