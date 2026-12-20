<!-- Capacity-qualified job proposal; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for capacity-qualified job proposal.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

plan requested quantity preserved and constrained gap disclosed without scheduling production

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Capacity-qualified job proposal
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

**Proposed; NotRun.** 12 units at one hour each against 10 verified hours => gap2
