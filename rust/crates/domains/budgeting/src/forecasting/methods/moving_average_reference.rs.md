<!-- Qualified observation population; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for qualified observation population.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

only same-basis verified historical actuals may be moving-average inputs; pending not actual

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Qualified observation population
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

**Proposed; NotRun.** Actual70 and unverified20 no implicit90 observation
