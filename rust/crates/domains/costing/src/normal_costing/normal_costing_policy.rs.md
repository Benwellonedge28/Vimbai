<!-- Normal basis version check; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for normal basis version check.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

use qualified compatible normal rate and actual activity without reclassifying planned activity actual

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Normal basis version check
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

**Proposed; NotRun.** 84000/28000h yields3/h; zero denominator no rate
