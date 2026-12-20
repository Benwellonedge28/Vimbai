<!-- Overhead applied vs unknown; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for overhead applied vs unknown.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

display measured activity and verified rate outputs, don't format missing as zero

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Overhead applied vs unknown
   ↓
Authorized Costing administrative readers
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

**Proposed; NotRun.** 84000 absorbed at28000h with rate3, zero denominator undefined
