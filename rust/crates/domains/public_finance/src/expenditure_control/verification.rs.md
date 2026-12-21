<!-- Headroom transition evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for headroom transition evidence.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

compare authority, committed and spent at one cut; ensure original decision doesn't repeat on retry

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Headroom transition evidence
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

**Proposed; NotRun.** New 40 refused with avail30; qualified 30 draw only reclassifies once
