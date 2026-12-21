<!-- Order versus accepted units; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for order versus accepted units.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

record approved order scope and accepted partial receipt independently, no expected costs per delivered alone

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Order versus accepted units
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

**Proposed; NotRun.** Seven accepted of10 ×2=14, three unresolved
