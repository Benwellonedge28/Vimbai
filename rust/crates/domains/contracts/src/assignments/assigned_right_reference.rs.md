<!-- Assigned right scope; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for assigned right scope.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

resolve designated holder and exact assigned right without touching unrelated waiver or other rights

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Assigned right scope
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

**Proposed; NotRun.** Unrelated waiver doesn't remove original right; mismatched actor rejected
