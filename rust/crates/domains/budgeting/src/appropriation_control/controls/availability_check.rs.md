<!-- Atomic headroom semantics; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for atomic headroom semantics.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

advisory availability read cannot be treated as successful hold, conditional owner receipt required

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Atomic headroom semantics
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

**Proposed; NotRun.** Two callers each see100, only one60 can commit
