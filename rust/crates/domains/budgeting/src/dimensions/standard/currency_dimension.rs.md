<!-- Native currency dimension pin; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for native currency dimension pin.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

preserve native currency axis and quote-qualified view separately; conversion never changes sources

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Native currency dimension pin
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

**Proposed; NotRun.** USD100/EUR100 distinct, approved 1.20 gives USD220 projection only
