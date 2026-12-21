<!-- Native scenario amounts; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for native scenario amounts.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

scope custom assumption values per currency; only approved conversion may produce projected comparable view

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Native scenario amounts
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

**Proposed; NotRun.** USD100 and EUR100 as separate basket; approved 1.20 yields USD220 advisory
