<!-- Receipt capacity uniqueness; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for receipt capacity uniqueness.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

each accepted quantity can fund at most one matching amount allocation at eligible scope

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Receipt capacity uniqueness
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

**Proposed; NotRun.** Accepted7 supports14 total and cannot be reused again
