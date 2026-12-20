<!-- Settlement proof classification; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for settlement proof classification.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

received invoice and qualified liability are not settlement or posted proof; no funds commands

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Settlement proof classification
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

**Proposed; NotRun.** 100 billed/75 liability/25 unresolved, posting unknown
