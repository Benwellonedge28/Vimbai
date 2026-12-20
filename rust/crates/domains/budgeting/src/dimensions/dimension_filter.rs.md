<!-- Boundary-safe filtered continuation; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for boundary-safe filtered continuation.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

cursor binds exact dimension predicate and snapshot; cancellation reports incomplete coverage

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Boundary-safe filtered continuation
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

**Proposed; NotRun.** 501 eligible rows on pinned filter survive two pages
