<!-- Competitive tie qualification; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for competitive tie qualification.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

pin score rubric and explicit tie policy before decisive award, scope bid visibility separately

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Competitive tie qualification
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

**Proposed; NotRun.** Two qualified same scores route review, neither auto selected
