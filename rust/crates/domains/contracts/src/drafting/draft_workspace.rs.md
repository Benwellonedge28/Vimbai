<!-- Draft workspace origin; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for draft workspace origin.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

preserve scoped drafts by request identity and original template edition, without submit authority

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Draft workspace origin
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

**Proposed; NotRun.** Converting twice produces one v1 draft after template v2 publishes
