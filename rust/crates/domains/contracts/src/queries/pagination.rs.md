<!-- Stable pinned contract cursor; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for stable pinned contract cursor.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

limit each page, continue same scope/cut and check visibility again, reject changed cuts

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Stable pinned contract cursor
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

**Proposed; NotRun.** Pause at three rows then resume without duplicates
