<!-- Pinned forecast input traversal; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for pinned forecast input traversal.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

freeze source and effect cut, stable row identity and scoped ordering across pages

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Pinned forecast input traversal
   ↓
Authorized Budgeting administrative readers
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

**Proposed; NotRun.** 501 rows gathered over two pages; later inputs don't change original cut
