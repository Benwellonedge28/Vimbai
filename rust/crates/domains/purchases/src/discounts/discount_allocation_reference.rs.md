<!-- Discount and charge incidence; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for discount and charge incidence.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

pin versioned distinct basis for discount/charge with exact currency; unlike instruments don't net by amount

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Discount and charge incidence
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

**Proposed; NotRun.** Shared .03 handled once; released retention not settled
