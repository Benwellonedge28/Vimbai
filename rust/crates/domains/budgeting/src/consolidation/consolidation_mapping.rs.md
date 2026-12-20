<!-- Cross-Book mapping parity; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for cross-book mapping parity.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

scoped account/source crosswalk verified by institutional owner; wrong Book retained unresolved

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Cross-Book mapping parity
   ↓
Authorized Budgeting administrative readers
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

**Proposed; NotRun.** Equal projection totals with one wrong Book not qualified
