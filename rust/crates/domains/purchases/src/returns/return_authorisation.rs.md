<!-- Return authority edition; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for return authority edition.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

approve exact eligible scope and pin original request ID, no new economic effect from replay

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Return authority edition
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

**Proposed; NotRun.** Approved2 remains2 after duplicate request, not4
