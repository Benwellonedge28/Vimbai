<!-- Indicator denominator and privacy; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for indicator denominator and privacy.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

define eligible target and qualified observation populations independently; no identifying records in aggregate

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Indicator denominator and privacy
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

**Proposed; NotRun.** Qualified73 vs planned100 with coverage gap, personal records withheld
