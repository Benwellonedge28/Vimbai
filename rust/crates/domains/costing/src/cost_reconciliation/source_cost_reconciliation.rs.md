<!-- Source crosswalk completeness; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for source crosswalk completeness.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

match exact historical identities including job, receipt and revision, not just totals

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Source crosswalk completeness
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

**Proposed; NotRun.** Swapped source links with equal costs block cutover
