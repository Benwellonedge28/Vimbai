<!-- Quantity and currency policy fence; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for quantity and currency policy fence.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

make applicability explicit before tolerance; absence of acceptance never qualified by amount

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Quantity and currency policy fence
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

**Proposed; NotRun.** One held unit leaves2.50 unresolved even if statement total equals order
