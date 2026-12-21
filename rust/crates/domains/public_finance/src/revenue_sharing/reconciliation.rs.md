<!-- Assessment and collection reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for assessment and collection reconciliation.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

compare owner-scoped assessed/collected/applied cuts explicitly, not netting unidentified effects

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Assessment and collection reconciliation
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

**Proposed; NotRun.** 100 assessed and30 observed unapplied show distinct measures
