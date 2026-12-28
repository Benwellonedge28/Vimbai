<!-- Simulation point and availability; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for simulation point and availability.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

return point and distinct interval status only after validation; output advisory

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Simulation point and availability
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

**Proposed; NotRun.** Estimate100 with absent coverage yields interval unavailable
