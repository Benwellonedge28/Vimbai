<!-- Edition-bound apportionment inputs; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for edition-bound apportionment inputs.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

past basis and rate retained, changed future rule doesn't revise earlier comparisons

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Edition-bound apportionment inputs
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

**Proposed; NotRun.** Earlier7 units with price change2 remain14 adverse
