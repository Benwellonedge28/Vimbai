<!-- Response window privacy; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for response window privacy.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

resolve current scope and admissible evaluation instant before revealing bid content or value count

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Response window privacy
   ↓
Authorized Procurement administrative readers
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

**Proposed; NotRun.** An early or unauthorized reader sees no bid values despite stored qualified ties
