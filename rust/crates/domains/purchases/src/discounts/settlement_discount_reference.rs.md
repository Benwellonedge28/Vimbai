<!-- Discount proof versus cash effect; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for discount proof versus cash effect.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

authorized settlement-related discount is evidence only; independent owner receipt needed for actual settlement

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Discount proof versus cash effect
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

**Proposed; NotRun.** Valid discount and released retention do not establish cash movement
