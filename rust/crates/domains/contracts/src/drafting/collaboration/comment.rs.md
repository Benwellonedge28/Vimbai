<!-- Scoped review comments; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for scoped review comments.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

redact comments that expose restricted attachment names and recipient metadata

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Scoped review comments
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

**Proposed; NotRun.** Viewer without document grant receives no hidden attachment information
