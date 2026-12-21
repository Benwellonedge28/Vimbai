<!-- Occurrence replay uniqueness; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for occurrence replay uniqueness.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

same schedule edition and occurrence signature return original outcome, no duplicated acquisition

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Occurrence replay uniqueness
   ↓
Authorized Purchases administrative readers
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

**Proposed; NotRun.** Duplicate occurrence retains accepted count one
