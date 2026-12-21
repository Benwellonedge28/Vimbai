<!-- Activity assignment identity; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for activity assignment identity.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

approved activity driver and target scope determine recipient separately from cost amount

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Activity assignment identity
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

**Proposed; NotRun.** Measured 3/1 on120 yields90/30, no reused eligible portion
