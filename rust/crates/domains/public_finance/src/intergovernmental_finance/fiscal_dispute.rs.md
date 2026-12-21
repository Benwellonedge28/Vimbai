<!-- Recorded mismatch case; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for recorded mismatch case.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

store flagged wrong party, preserve old receipt and block affected elimination without writing source journals

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Recorded mismatch case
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

**Proposed; NotRun.** Equal-value loan with wrong counterparty opens unresolved item
