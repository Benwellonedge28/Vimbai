<!-- Scope-specific responsibility; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for scope-specific responsibility.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

capture entrusted actor/institution and fiscal year without inferring cross-scope grant

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Scope-specific responsibility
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

**Proposed; NotRun.** A approved under F1 doesn't qualify same role in B
