<!-- Native and restricted scope balance; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for native and restricted scope balance.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

don’t sum incompatible currencies or unrestricted/restricted classes without explicit comparable read

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Native and restricted scope balance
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

**Proposed; NotRun.** USD100 available and EUR100 restricted cannot become 200 available
