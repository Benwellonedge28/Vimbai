<!-- Investment review mandate scope; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for investment review mandate scope.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

track competent institution and operative fiscal-year authority; not authorizing investment or new grant

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Investment review mandate scope
   ↓
Authorized Public Finance administrative readers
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

**Proposed; NotRun.** F1 mandate in A cannot qualify same role in B
