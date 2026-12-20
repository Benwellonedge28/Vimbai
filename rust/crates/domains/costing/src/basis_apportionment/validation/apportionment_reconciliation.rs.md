<!-- Amounts and identity conservation; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for amounts and identity conservation.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

sum exact outputs and residual for matching scoped basis/revision only; verify recipients separately

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Amounts and identity conservation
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

**Proposed; NotRun.** 33.34+33.34+33.33=100.01 in stable order
