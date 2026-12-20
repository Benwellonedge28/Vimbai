<!-- Independent physical movement reference; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for independent physical movement reference.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

carry owner movement basis and proposed cost measure separately, don't create stock transaction

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Independent physical movement reference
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

**Proposed; NotRun.** 2 WIP50% ->1 equivalent, 2 physical preserved
