<!-- Return condition evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for return condition evidence.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

record item evaluation separately from logistics, supplier confirmation and cash effects

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Return condition evidence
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

**Proposed; NotRun.** Condition qualifies two but supplier acknowledgement one; no refund
