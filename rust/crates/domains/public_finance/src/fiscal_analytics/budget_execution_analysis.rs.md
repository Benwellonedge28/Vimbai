<!-- Same-cut commitment/spend analysis; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for same-cut commitment/spend analysis.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

exact approving cap and both consumption classes from owner evidence required; no implied cash effect

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Same-cut commitment/spend analysis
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

**Proposed; NotRun.** 100 cap,70 hold,30 conversion yields40/30/30
