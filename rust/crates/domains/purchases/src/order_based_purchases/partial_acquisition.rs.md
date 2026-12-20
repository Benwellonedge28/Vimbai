<!-- Partial acquisition qualification; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for partial acquisition qualification.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

read independently accepted receipt only and keep unresolved units beyond accepted portion

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Partial acquisition qualification
   ↓
Authorized Purchases administrative readers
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

**Proposed; NotRun.** 9 accepted of12, one held and two missing stays3 unresolved
