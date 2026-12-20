<!-- Draft attachment minimization; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for draft attachment minimization.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

require independent document-view grant before any title or related count disclosure

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Draft attachment minimization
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

**Proposed; NotRun.** Authorized draft viewer without attachment grant sees no hidden metadata
