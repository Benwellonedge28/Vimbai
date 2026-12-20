<!-- Physical and valuation tie-out; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for physical and valuation tie-out.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

reconcile owner physical flows and exact cost measure independently, no stock mutation

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Physical and valuation tie-out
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

**Proposed; NotRun.** 7 complete+2 WIP+1 loss=10; 2WIP50% gives one equivalent
