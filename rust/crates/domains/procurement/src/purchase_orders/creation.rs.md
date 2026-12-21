<!-- Order creation authority check; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for order creation authority check.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

approved demand is not qualified purchasing authority; preserve intent without order effects

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Order creation authority check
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

**Proposed; NotRun.** Need12 without authority: no order, stock or payable
