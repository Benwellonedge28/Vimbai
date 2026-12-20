<!-- Stable party mapping edition; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for stable party mapping edition.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

pin original fiscal party-link revision, do not apply later party edits to prior signed records

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Stable party mapping edition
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

**Proposed; NotRun.** Wrong counterparty survives as unresolved discrepancy, source unchanged
