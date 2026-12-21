<!-- Receipt-bound approval authority; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for receipt-bound approval authority.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

confirm applicable Security decision and exact submitted edition before using approval evidence

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Receipt-bound approval authority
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

**Proposed; NotRun.** Unresolved Security for B blocks effect despite readable record A
