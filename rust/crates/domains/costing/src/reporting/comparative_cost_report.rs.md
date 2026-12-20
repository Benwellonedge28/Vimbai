<!-- Scoped native versus measure totals; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for scoped native versus measure totals.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

mixed currencies remain basket; exact reporting quote required for blended advisory view

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Scoped native versus measure totals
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

**Proposed; NotRun.** USD100+EUR100 under approved rate1.20 gives220 projected only
