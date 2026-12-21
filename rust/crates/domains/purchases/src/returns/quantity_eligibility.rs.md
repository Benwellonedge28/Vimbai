<!-- Eligible accepted capacity; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for eligible accepted capacity.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

only original accepted quantities net prior qualified returns may be used, not held or unreceived

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Eligible accepted capacity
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

**Proposed; NotRun.** Of9 accepted,2 authorized; only1 independently received so remainder stays
