<!-- Effect receipt lookup; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for effect receipt lookup.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

same scoped original operation resolves owner effect before reissue; index dedup independent of amount similarity

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Effect receipt lookup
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

**Proposed; NotRun.** Lost AP response does not apply supplier balance twice
