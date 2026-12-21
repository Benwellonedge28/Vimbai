<!-- Immutable common contract basis; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for immutable common contract basis.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

share only exact adopted edition refs with historical effective dates, no silent current-head ref substitution

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Immutable common contract basis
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

**Proposed; NotRun.** Future effective change keeps old edition immutable
