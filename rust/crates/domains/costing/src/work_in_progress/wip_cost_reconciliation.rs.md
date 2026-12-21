<!-- WIP flow and valuation reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for wip flow and valuation reconciliation.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

validate physical conservation independently from exact equivalent quantity calculation

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
WIP flow and valuation reconciliation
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

**Proposed; NotRun.** 7 complete+2 WIP+1 loss=10 physical, WIP=1 equivalent
