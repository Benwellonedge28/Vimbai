<!-- Target vs observed result; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for target vs observed result.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

retain target and owner-verified source actual separately from unresolved observations

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Target vs observed result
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

**Proposed; NotRun.** 100 target and70 actual with pending20 remain three distinct values
