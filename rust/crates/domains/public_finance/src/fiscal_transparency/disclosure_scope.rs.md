<!-- Scoped aggregate privacy; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for scoped aggregate privacy.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

filter eligible reported population and output source/coverage facts without beneficiary details

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Scoped aggregate privacy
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

**Proposed; NotRun.** 100 planned 73 observed leave gap, no beneficiary identities
