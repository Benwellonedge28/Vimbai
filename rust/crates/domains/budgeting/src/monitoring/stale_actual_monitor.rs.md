<!-- Stale actuals evidence signal; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for stale actuals evidence signal.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

check independent actual source coverage and age without treating unverified receipts as current actual

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Stale actuals evidence signal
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

**Proposed; NotRun.** 70 verified remains separate while pending20 doesn't update trusted total
