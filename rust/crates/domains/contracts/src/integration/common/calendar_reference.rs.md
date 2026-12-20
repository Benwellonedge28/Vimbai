<!-- Versioned calendar evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for versioned calendar evidence.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

approved calendar dictates deadlines only; successful transmission not legal receipt

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Versioned calendar evidence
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

**Proposed; NotRun.** Notice attempted under approved exception yet delivery unknown
