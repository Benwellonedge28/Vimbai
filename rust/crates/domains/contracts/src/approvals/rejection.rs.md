<!-- Rejection prevents approval effect; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for rejection prevents approval effect.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

record exact rejected edition; no signature-only override or inferred result for successor

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Rejection prevents approval effect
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

**Proposed; NotRun.** B signature without approved B fails, no execution
