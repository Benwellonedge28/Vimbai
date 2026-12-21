<!-- Restricted fund representation; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for restricted fund representation.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

keep separate native restricted records; no draw or settlement from custody label

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Restricted fund representation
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

**Proposed; NotRun.** EUR100 restricted and USD100 available remain distinct
