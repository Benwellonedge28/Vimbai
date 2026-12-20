<!-- Weighted cost attribution; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for weighted cost attribution.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

use only approved driver weights; constrain eligible input portion across methods

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Weighted cost attribution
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

**Proposed; NotRun.** 120 with weights3 and1 =>90 and30; second method rejects reuse
