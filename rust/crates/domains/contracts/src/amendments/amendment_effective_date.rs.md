<!-- Effective interval fence; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for effective interval fence.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

apply qualified successor only from recorded approved effective instant

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Effective interval fence
   ↓
Authorized Contracts administrative readers
~~~

# Scalability

Page matching scoped evidence against fixed cut; report incomplete reads.

# Determinism

Pin source identity, dimensions, effective cut and applicable policy edition.

# Resource safety

Keep prior evidence immutable on conflict or cancellation with no inferred external effect.

# Errors

WrongScope, BasisMismatch, EvidenceMissing or Incomplete as applicable.

# Serialization

Versioned scoped identities, exact supplied values and explicit evidence status.

# Testing

**Proposed; NotRun.** Future amendment does not alter earlier views
