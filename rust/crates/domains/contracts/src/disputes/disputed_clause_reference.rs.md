<!-- Operative disputed term edition; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for operative disputed term edition.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

record exact edition and accepted/disputed role; no generic assent across terms

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Operative disputed term edition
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

**Proposed; NotRun.** Only one of two disputed terms accepted
