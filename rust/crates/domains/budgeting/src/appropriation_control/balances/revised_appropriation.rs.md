<!-- Revision-specific adjusted amount; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for revision-specific adjusted amount.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

bind revised amount to successor approval, not inherited original authority

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Revision-specific adjusted amount
   ↓
Authorized Budgeting administrative readers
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

**Proposed; NotRun.** R2 cannot activate using approval R1
