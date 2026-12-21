<!-- Novation case disposition; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for novation case disposition.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

record review with operative predecessor and qualified continuing-party consent required

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Novation case disposition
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

**Proposed; NotRun.** Attempt without required consent refused; no duplicate active successor
