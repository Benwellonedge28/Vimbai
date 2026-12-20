<!-- Immutable supplier invoice revision; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for immutable supplier invoice revision.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

freeze original receipt and purchase terms; changed scope/material price requires owner review

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Immutable supplier invoice revision
   ↓
Authorized Purchases administrative readers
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

**Proposed; NotRun.** Revision V2 cannot use V1 order approval
