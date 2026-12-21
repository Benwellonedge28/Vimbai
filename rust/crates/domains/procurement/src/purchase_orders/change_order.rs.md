<!-- Change-order scope fence; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for change-order scope fence.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

amend quantity or price via qualified successor; stale approved digest doesn't authorize

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Change-order scope fence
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

**Proposed; NotRun.** R1 approval fails against changed R2
