<!-- Funding-source restrictions approval; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for funding-source restrictions approval.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

approval for restricted source not general draw authority and currency basis always explicit

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Funding-source restrictions approval
   ↓
Authorized Public Finance administrative readers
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

**Proposed; NotRun.** EUR100 restricted stays separate from USD100 available
