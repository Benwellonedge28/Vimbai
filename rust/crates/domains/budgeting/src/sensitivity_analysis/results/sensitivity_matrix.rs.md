<!-- Currency-aware sensitivity cells; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for currency-aware sensitivity cells.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

matrix retains native currency labels with quote-qualified comparable totals only as projections

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Currency-aware sensitivity cells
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

**Proposed; NotRun.** USD100/EUR100 separate; qualified 1.20 gives optional220 projection
