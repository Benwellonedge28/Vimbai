<!-- Native currency and restriction proof; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for native currency and restriction proof.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

cross-currency projection can be shown only with qualified quote and not restrict-to-available reclassification

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Native currency and restriction proof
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

**Proposed; NotRun.** USD100 usable and EUR100 restricted remain distinct
