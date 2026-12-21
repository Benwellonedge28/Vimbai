<!-- Collection metric population lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for collection metric population lineage.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

qualified metric separates verified collected from applied amounts and retains explicit denominator

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Collection metric population lineage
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

**Proposed; NotRun.** Assessment100 and collection30 leave original receivable until independent application
