<!-- Scoped dimension member index; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for scoped dimension member index.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

resolve scoped ID by kind and revision, not shared labels

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Scoped dimension member index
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

**Proposed; NotRun.** Two different department IDs remain retrievable under same account
