<!-- Allocation scope and counted quantities; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for allocation scope and counted quantities.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

require complete nonoverlapping line/recipient capacity; held unit not eligible

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Allocation scope and counted quantities
   ↓
Authorized Procurement administrative readers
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

**Proposed; NotRun.** Accepted9 vs10 received at USD2.50 => USD22.50 eligible
