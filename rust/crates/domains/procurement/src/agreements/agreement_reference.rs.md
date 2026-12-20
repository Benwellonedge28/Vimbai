<!-- Exact operative agreement reference; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for exact operative agreement reference.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

one Book and agreement edition pin current terms, new scope requires new approval

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Exact operative agreement reference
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

**Proposed; NotRun.** Approval for R1 doesn't authenticate change in R2 price
