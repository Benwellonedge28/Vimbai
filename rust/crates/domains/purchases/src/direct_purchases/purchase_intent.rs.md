<!-- Purchase intent boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for purchase intent boundary.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

draft/acquisition intent distinct from accepted invoice and posting outcome

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Purchase intent boundary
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

**Proposed; NotRun.** Approved intent plus linked invoice but no posting receipt stays not confirmed posted
