<!-- Capital commitment read evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for capital commitment read evidence.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

original commitment lineage and authoritative actual usage separate from projection

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Capital commitment read evidence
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

**Proposed; NotRun.** 100 approved,70 held,30 applied =>40 held,30 spent,30 available
