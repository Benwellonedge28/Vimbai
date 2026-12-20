<!-- Qualified residual and assigned amounts; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for qualified residual and assigned amounts.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

exact assigned sum plus unallocated amount equals scoped pool; preserve typed undefined result distinctly

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Qualified residual and assigned amounts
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

**Proposed; NotRun.** Equal recipients split100.01 exactly; zero driver leaves100.01
