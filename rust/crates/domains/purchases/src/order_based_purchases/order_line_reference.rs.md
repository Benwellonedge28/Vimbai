<!-- Order-line quantity lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for order-line quantity lineage.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

preserve ordered vs received, accepted and held quantities on exact unit line

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Order-line quantity lineage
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

**Proposed; NotRun.** 12 ordered,10 physically received, only9 accepted,3 unresolved
