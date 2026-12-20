<!-- Revenue source fund evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for revenue source fund evidence.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

assessment and observed collection classify separately; unapplied observation no receivable effect

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Revenue source fund evidence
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

**Proposed; NotRun.** Assessed100 collected30, receiver application missing =>100 receivable remains
