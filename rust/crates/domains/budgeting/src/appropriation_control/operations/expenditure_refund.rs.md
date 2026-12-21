<!-- Refund evidence read boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for refund evidence read boundary.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

unverified refund observation remains separate from qualified Accounting correction; no refund initiated

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Refund evidence read boundary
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

**Proposed; NotRun.** 70 actual remains verified when unverified amount20 exists
