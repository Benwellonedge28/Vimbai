<!-- Witness evidence scope; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for witness evidence scope.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

witness reference tracks candidate edition and source, not receipt for other prerequisites

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Witness evidence scope
   ↓
Authorized Contracts administrative readers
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

**Proposed; NotRun.** Witness attachment alone does not qualify unresolved condition on B
