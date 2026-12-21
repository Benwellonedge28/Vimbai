<!-- Three-way match independent bases; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for three-way match independent bases.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

align qualified order, invoice and receipt by scoped IDs; no amount-only relationship

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Three-way match independent bases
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

**Proposed; NotRun.** Only22.50 qualifies against25 with nine accepted, wrong supplier refused
