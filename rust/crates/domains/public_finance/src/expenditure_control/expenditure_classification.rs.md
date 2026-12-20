<!-- Purpose-coded expenditure; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for purpose-coded expenditure.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

classification tracks exact purpose and interval under qualified policy without generating authorization

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Purpose-coded expenditure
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

**Proposed; NotRun.** Wrong purpose even with matching amount refuses
