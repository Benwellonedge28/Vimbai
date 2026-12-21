<!-- Shared line charge conservation; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for shared line charge conservation.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

allocate approved exact charges without mutating invoice nor treating charge as settlement

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Shared line charge conservation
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

**Proposed; NotRun.** USD.03 splits.01/.02 exactly once
