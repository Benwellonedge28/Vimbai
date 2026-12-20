<!-- Evidence query metadata minimization; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for evidence query metadata minimization.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

require source visibility independently and hide protected IDs, names or error details

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Evidence query metadata minimization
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

**Proposed; NotRun.** Viewer without attached privilege learns no raw evidence or hidden count
