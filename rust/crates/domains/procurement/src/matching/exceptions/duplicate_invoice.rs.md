<!-- Scoped immutable evidence dedup; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for scoped immutable evidence dedup.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

duplicate references resolve original qualified decision; same amount by different supplier cannot replace it

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Scoped immutable evidence dedup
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

**Proposed; NotRun.** Exact lost ACK recovers one decision; changed supplier is conflict
