<!-- Prior WIP opening snapshot; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for prior wip opening snapshot.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

preserve original accepted closed value when later correction changes successor

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Prior WIP opening snapshot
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

**Proposed; NotRun.** Prior closed USD60 retained; authorized15 results75 on successor
