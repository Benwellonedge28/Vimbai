<!-- Exact residual and allocation output; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for exact residual and allocation output.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

expose known assigned line totals and unassigned exact money with reason

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Exact residual and allocation output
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

**Proposed; NotRun.** 100.01 fully split, or all100.01 unassigned under zero basis
