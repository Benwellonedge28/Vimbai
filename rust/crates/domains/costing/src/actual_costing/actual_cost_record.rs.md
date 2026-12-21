<!-- Cost actual capture lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for cost actual capture lineage.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

use qualified owner source ID and immutable correction, no estimate as actual

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Cost actual capture lineage
   ↓
Authorized Costing administrative readers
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

**Proposed; NotRun.** 20 capture twice then22 correction qualifies22
