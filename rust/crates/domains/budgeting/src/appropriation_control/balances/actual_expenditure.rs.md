<!-- Actual versus pending appropriation use; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for actual versus pending appropriation use.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

include only independently qualified actual posting inputs, preserve pending evidence separately

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Actual versus pending appropriation use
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

**Proposed; NotRun.** 100 approved,70 actual,20 unverified =>70 verified
