<!-- Direct receipt scope; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for direct receipt scope.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

record exact purchase reference and provisional receipt, retain held quantity until qualified acceptance

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Direct receipt scope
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

**Proposed; NotRun.** 12 ordered; nine of ten received qualify, one held
