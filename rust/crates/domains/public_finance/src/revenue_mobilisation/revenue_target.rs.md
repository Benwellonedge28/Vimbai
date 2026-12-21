<!-- Target versus assessed and collected; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for target versus assessed and collected.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

retain target, assessed and verified applied values independently, without zero defaults

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Target versus assessed and collected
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

**Proposed; NotRun.** 100 assessment and30 collection don't by themselves establish applied revenue
