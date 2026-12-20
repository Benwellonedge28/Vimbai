<!-- Currency-separate fiscal exposure; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for currency-separate fiscal exposure.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

no adding across currencies without quoted basis; restricted remains restricted after valuation

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Currency-separate fiscal exposure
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

**Proposed; NotRun.** USD100 free and EUR100 restricted remain independently scoped
