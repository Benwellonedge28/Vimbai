<!-- Terms snapshot immutability; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for terms snapshot immutability.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

record exact terms and owner scope; amendment not fallback to latest

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Terms snapshot immutability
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

**Proposed; NotRun.** V2 changed price doesn't inherit V1 approval
