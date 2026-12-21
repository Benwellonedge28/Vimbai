<!-- Forecast revision immutability; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for forecast revision immutability.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

record new revision digest; existing approval and Accounting receipts never carry to an edited revision

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Forecast revision immutability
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

**Proposed; NotRun.** Approved R1 not an approval for changed R2
