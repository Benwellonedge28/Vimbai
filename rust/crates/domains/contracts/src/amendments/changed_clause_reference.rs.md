<!-- Scoped clause assent; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for scoped clause assent.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

preserve term-specific resolved revision and evidence boundary independently of remaining disputed clause

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Scoped clause assent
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

**Proposed; NotRun.** Assent to one of two terms does not resolve both
