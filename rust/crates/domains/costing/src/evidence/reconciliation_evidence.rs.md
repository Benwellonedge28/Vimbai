<!-- Migration proof beyond totals; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for migration proof beyond totals.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

require source/revision crosswalk scope equality and exact evidence coverage before cutover

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Migration proof beyond totals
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

**Proposed; NotRun.** Equal aggregate with job swaps keeps old route
