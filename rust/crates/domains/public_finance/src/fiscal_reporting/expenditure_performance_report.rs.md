<!-- Expenditure report proof class; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for expenditure report proof class.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

spend reported posted only on independent owner evidence, no implied completion from approval flag

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Expenditure report proof class
   ↓
Authorized Public Finance administrative readers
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

**Proposed; NotRun.** Approved authority and attached evidence without posting still unverified
