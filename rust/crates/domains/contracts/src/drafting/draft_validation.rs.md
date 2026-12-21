<!-- Validation without draft loss; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for validation without draft loss.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

explicit missing-field failure blocks submission only, leaves draft and original edition intact

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Validation without draft loss
   ↓
Authorized Contracts administrative readers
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

**Proposed; NotRun.** v1 draft survives v2 publication and absent required field
