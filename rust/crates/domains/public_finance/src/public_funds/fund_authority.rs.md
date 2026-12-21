<!-- Fund authority receipt basis; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for fund authority receipt basis.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

record originating approved actor/action/scope and authorized expiry; no legal status inferred from title

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Fund authority receipt basis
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

**Proposed; NotRun.** A/F1 mandate doesn't admit same-role B
