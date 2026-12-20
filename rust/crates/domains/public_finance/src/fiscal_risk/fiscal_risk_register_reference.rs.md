<!-- Exposure register evidence provenance; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for exposure register evidence provenance.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

use existing source risk identifier and projection lineage; missing trigger remains explicitly unavailable

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Exposure register evidence provenance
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

**Proposed; NotRun.** Guarantee USD5–15 scenario is not evidence of actual USD10 liability
