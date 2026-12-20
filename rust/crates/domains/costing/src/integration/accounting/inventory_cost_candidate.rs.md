<!-- Inventory costing eligibility handoff; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for inventory costing eligibility handoff.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

send qualified equivalent-unit and physical-unit evidence as separate types, no stock write

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Inventory costing eligibility handoff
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

**Proposed; NotRun.** 10 physical units and 1 WIP equivalent disclosed distinctly
