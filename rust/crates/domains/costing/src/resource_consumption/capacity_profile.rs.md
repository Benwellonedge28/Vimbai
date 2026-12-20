<!-- Capacity profile evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for capacity profile evidence.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

approved measured profile and model demand remain independent with explicit unresolved gap

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Capacity profile evidence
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

**Proposed; NotRun.** 12 model units vs10 verified capacity yields gap2
